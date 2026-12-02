//! Persistent CPU service prototype. Workers borrow immutable scene during a batch.
use crate::{bvh::{Bvh,RefitStats},world_changes::{DerivedScene,ChangeSet,SceneRevision},scene::V};
use std::{collections::BTreeMap,sync::{Arc,atomic::{AtomicBool,AtomicUsize,Ordering}},thread::JoinHandle};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Ticket{view:u64,serial:u64,generation:u64,pub start:u32,pub count:u32}
pub struct Batch{pub ticket:Ticket,pub cancel:Arc<AtomicBool>}
struct View{width:usize,height:usize,camera:u64,generation:u64,samples:u32,sum:Vec<V>,moments:Vec<f64>,measured:u32,pending:Option<Batch>}
pub struct Service{scene:Arc<DerivedScene>,views:BTreeMap<u64,View>,serial:u64,lighting:u64,materials:u64,integrator:u64,active:Arc<AtomicUsize>,max_jobs:usize,pool:crate::worker_pool::Pool,foreground:Option<u64>,maintenance:Option<Rebuild>,checked_revision:Option<SceneRevision>}
fn luminance(v:V)->f64{0.2722287*v[0] as f64+0.6740818*v[1] as f64+0.0536895*v[2] as f64}
struct JobPermit(Arc<AtomicUsize>);
impl Drop for JobPermit{fn drop(&mut self){self.0.fetch_sub(1,Ordering::AcqRel);}}
pub struct RenderJob{ticket:Ticket,worker:std::sync::mpsc::Receiver<Option<(Vec<V>,Vec<f64>)>>,result:Option<Option<(Vec<V>,Vec<f64>)>>}
impl RenderJob{pub fn ready(&mut self)->bool{if self.result.is_some(){return true}match self.worker.try_recv(){Ok(v)=>{self.result=Some(v);true},Err(std::sync::mpsc::TryRecvError::Disconnected)=>{self.result=Some(None);true},Err(_)=>false}}}
#[derive(Debug,PartialEq,Eq)]
pub enum Maintenance{Idle,Started,Running,Adopted,Discarded}
pub struct Rebuild{revision:SceneRevision,worker:JoinHandle<Result<Bvh,&'static str>>}
impl Service{
 pub fn new(scene:DerivedScene)->Self{Self{scene:Arc::new(scene),views:BTreeMap::new(),serial:0,lighting:0,materials:0,integrator:0,active:Arc::new(AtomicUsize::new(0)),max_jobs:2,pool:crate::worker_pool::Pool::new(2,2),foreground:None,maintenance:None,checked_revision:None}}
 pub fn scene(&self)->&DerivedScene{&self.scene}
 fn reset(v:&mut View){if let Some(b)=v.pending.take(){b.cancel.store(true,Ordering::Release);}v.generation=v.generation.checked_add(1).expect("generation exhausted");v.samples=0;v.sum.fill([0.;3]);v.moments.fill(0.);v.measured=0;}
 fn reset_all(&mut self){for v in self.views.values_mut(){Self::reset(v)}}
 pub fn apply(&mut self,c:ChangeSet)->Result<RefitStats,&'static str>{let stats=Arc::make_mut(&mut self.scene).apply(c)?;self.reset_all();Ok(stats)}
 pub fn replace_scene(&mut self,scene:DerivedScene){self.scene=Arc::new(scene);self.checked_revision=None;self.reset_all();}
 pub fn optical_revision(&mut self,lighting:u64,materials:u64,integrator:u64){if (lighting,materials,integrator)!=(self.lighting,self.materials,self.integrator){self.lighting=lighting;self.materials=materials;self.integrator=integrator;self.reset_all();}}
 pub fn configure(&mut self,id:u64,width:usize,height:usize,camera:u64)->Result<(),&'static str>{
 let n=width.checked_mul(height).filter(|&n|n>0&&n<=4194304).ok_or("invalid extent")?;
 let other:usize=self.views.iter().filter(|(k,_)|**k!=id).map(|(_,v)|v.sum.len()).sum();
 if other+n>4194304{return Err("aggregate viewport pixel budget exhausted")}
 if let Some(v)=self.views.get_mut(&id){if (v.width,v.height,v.camera)==(width,height,camera){return Ok(())}Self::reset(v);v.width=width;v.height=height;v.camera=camera;v.sum=vec![[0.;3];n];v.moments=vec![0.;n];}
 else{if self.views.len()>=4{return Err("viewport limit")}self.views.insert(id,View{width,height,camera,generation:0,samples:0,sum:vec![[0.;3];n],moments:vec![0.;n],measured:0,pending:None});}Ok(())
 }
 pub fn begin(&mut self,id:u64,count:u32)->Result<Batch,&'static str>{
 let v=self.views.get_mut(&id).ok_or("unknown viewport")?;
 if count==0||v.pending.is_some()||v.samples.checked_add(count).is_none(){return Err("invalid batch")}
 self.serial=self.serial.checked_add(1).ok_or("serial exhausted")?;
 let ticket=Ticket{view:id,serial:self.serial,generation:v.generation,start:v.samples,count};
 let cancel=Arc::new(AtomicBool::new(false));v.pending=Some(Batch{ticket,cancel:cancel.clone()});Ok(Batch{ticket,cancel})
 }
 pub fn cancel(&mut self,t:Ticket)->bool{if let Some(v)=self.views.get_mut(&t.view){if v.pending.as_ref().is_some_and(|b|b.ticket==t){v.pending.take().unwrap().cancel.store(true,Ordering::Release);return true}}false}
 pub fn complete(&mut self,t:Ticket,sum:&[V])->Result<(),&'static str>{
 let v=self.views.get_mut(&t.view).ok_or("unknown viewport")?;
 if !v.pending.as_ref().is_some_and(|b|b.ticket==t&&!b.cancel.load(Ordering::Acquire)){return Err("stale batch")}
 if sum.len()!=v.sum.len()||sum.iter().zip(&v.sum).any(|(a,b)|(0..3).any(|i|!a[i].is_finite()||!(a[i]+b[i]).is_finite())){return Err("invalid radiance")}
 for (a,b) in v.sum.iter_mut().zip(sum){for i in 0..3{a[i]+=b[i]}}v.samples+=t.count;v.pending=None;Ok(())
 }
 pub fn set_foreground(&mut self,id:u64)->Result<(),&'static str>{if !self.views.contains_key(&id){return Err("unknown viewport")}self.foreground=Some(id);Ok(())}
 pub fn active_jobs(&self)->usize{self.active.load(Ordering::Acquire)}
 pub fn launch(&mut self,id:u64,count:u32,sample:impl Fn(&DerivedScene,usize,u32)->V+Send+Sync+'static)->Result<RenderJob,&'static str>{
 if self.active.load(Ordering::Acquire)>=self.max_jobs{return Err("worker budget exhausted")}
 if count>16{return Err("interactive batch exceeds sample budget")}
 let b=self.begin(id,count)?;self.active.fetch_add(1,Ordering::AcqRel);let permit=JobPermit(self.active.clone());let ticket=b.ticket;let n=self.views[&id].sum.len();let scene=self.scene.clone();
 let worker=self.pool.submit(self.foreground==Some(id),move||{
 let _permit=permit;
 let mut sums=vec![[0.;3];n];let mut moments=vec![0f64;n];
 for (i,p) in sums.iter_mut().enumerate(){for frame in ticket.start..ticket.start+ticket.count{
 if b.cancel.load(Ordering::Acquire){return None}
 let v=sample(&scene,i,frame);let l=luminance(v);moments[i]+=l*l;for c in 0..3{p[c]+=v[c]}
 }}Some((sums,moments))
 });match worker{Ok(worker)=>Ok(RenderJob{ticket,worker,result:None}),Err(e)=>{self.cancel(ticket);Err(e)}}
 }
 pub fn finish_job(&mut self,mut job:RenderJob)->Result<(),&'static str>{
 let t=job.ticket;match job.result.take().or_else(||job.worker.recv().ok()){Some(Some((sum,moments)))=>{let r=self.complete(t,&sum);if r.is_err(){self.cancel(t);}else{let v=self.views.get_mut(&t.view).unwrap();if v.measured==t.start{for (a,b) in v.moments.iter_mut().zip(moments){*a+=b;}v.measured+=t.count;}}r},_=>{self.cancel(t);Err("cancelled or failed worker")}}
 }
 pub fn render_batch(&mut self,id:u64,count:u32,sample:impl Fn(&DerivedScene,usize,u32)->V+Sync)->Result<(),&'static str>{
 let b=self.begin(id,count)?;let n=self.views[&id].sum.len();let mut sums=vec![[0.;3];n];
 let scene=&self.scene;let workers=std::thread::available_parallelism().map_or(1,|n|n.get()).min(n);
 let chunk=(n+workers-1)/workers;
 std::thread::scope(|scope|{for (k,part) in sums.chunks_mut(chunk).enumerate(){let sample=&sample;let cancel=&b.cancel;scope.spawn(move||{for (i,p) in part.iter_mut().enumerate(){if cancel.load(Ordering::Acquire){return}for frame in b.ticket.start..b.ticket.start+b.ticket.count{let v=sample(scene,k*chunk+i,frame);for c in 0..3{p[c]+=v[c]}}}});}});
 let result=self.complete(b.ticket,&sums);if result.is_err(){self.cancel(b.ticket);}result
 }
 pub fn variance(&self,id:u64)->Option<Vec<f32>>{let v=self.views.get(&id)?;if v.measured!=v.samples||v.samples<2{return None}let n=v.samples as f64;Some(v.sum.iter().zip(&v.moments).map(|(s,q)|((q-luminance(*s).powi(2)/n).max(0.)/(n*(n-1.))) as f32).collect())}
 pub fn generation(&self,id:u64)->Option<u64>{self.views.get(&id).map(|v|v.generation)}
 pub fn sample_count(&self,id:u64)->Option<u32>{self.views.get(&id).map(|v|v.samples)}
 pub fn pause(&mut self,id:u64)->Result<(),&'static str>{let v=self.views.get_mut(&id).ok_or("unknown viewport")?;Self::reset(v);Ok(())}
 pub fn image(&self,id:u64)->Option<(u32,Vec<V>)>{let v=self.views.get(&id)?;Some((v.samples,v.sum.iter().map(|p|p.map(|x|x/v.samples.max(1) as f32)).collect()))}
 pub fn rebuild(&self,binned:bool)->Rebuild{let revision=self.scene.revision();let snapshot=self.scene.clone();Rebuild{revision,worker:std::thread::spawn(move||Bvh::with_binned(snapshot.bvh().triangles().to_vec(),binned))}}
 /// Call from an idle/maintenance tick, not the pointer event path.
 pub fn maintain(&mut self,threshold:f64,binned:bool)->Result<Maintenance,&'static str>{
 if !threshold.is_finite()||threshold<=1.{return Err("invalid quality threshold")}
 if let Some(r)=self.maintenance.as_ref(){
 if !r.ready(){return Ok(Maintenance::Running)}
 let r=self.maintenance.take().unwrap();
 return self.finish_rebuild(r).map(|ok|if ok{Maintenance::Adopted}else{self.checked_revision=None;Maintenance::Discarded})
 }
 let revision=self.scene.revision();
 if self.checked_revision==Some(revision){return Ok(Maintenance::Idle)}
 let quality=self.scene.bvh().quality(threshold)?;
 self.checked_revision=Some(revision);
 if quality.rebuild_recommended{self.maintenance=Some(self.rebuild(binned));Ok(Maintenance::Started)}else{Ok(Maintenance::Idle)}
 }
 pub fn finish_rebuild(&mut self,r:Rebuild)->Result<bool,&'static str>{let b=r.worker.join().map_err(|_|"rebuild panic")??;if r.revision!=self.scene.revision(){return Ok(false)}Ok(Arc::make_mut(&mut self.scene).replace_acceleration(r.revision,b))}
}
impl Rebuild{pub fn ready(&self)->bool{self.worker.is_finished()}}
#[cfg(test)]mod tests{
 use super::*;use crate::{triangle::Triangle,world_changes::VertexEdit};
 #[test]fn measured_variance(){let a=SceneRevision{branch:1,topology:1,geometry:1};let mut s=Service::new(DerivedScene::new(Bvh::with_binned(vec![],false).unwrap(),a));s.configure(1,1,1,1).unwrap();let j=s.launch(1,2,|_,_,f|[f as f32*2.;3]).unwrap();s.finish_job(j).unwrap();assert!((s.variance(1).unwrap()[0]-1.).abs()<1e-5);s.pause(1).unwrap();assert!(s.variance(1).is_none());}
 #[test]fn asynchronous_edit_rejects_old_frame(){
 let vertices=[[0.,0.,0.],[1.,0.,0.],[0.,1.,0.]];let a=SceneRevision{branch:1,topology:1,geometry:1};
 let mut s=Service::new(DerivedScene::new(Bvh::with_binned(vec![Triangle{vertices,object:1,material:0}],false).unwrap(),a));
 s.configure(1,2,2,1).unwrap();let (started,rx)=std::sync::mpsc::channel();let (release,wait)=std::sync::mpsc::channel();
 let wait=std::sync::Mutex::new(wait);
 let job=s.launch(1,1,move|scene,i,_|{if i==0{started.send(()).unwrap();wait.lock().unwrap().recv().unwrap();}assert_eq!(scene.revision(),a);[1.;3]}).unwrap();
 rx.recv().unwrap();let b=SceneRevision{geometry:2,..a};
 s.apply(ChangeSet{base:a,next:b,edits:vec![VertexEdit{object:1,triangle:0,vertices:vertices.map(|p|[p[0],p[1],2.])}]}).unwrap();
 release.send(()).unwrap();assert!(s.finish_job(job).is_err());assert_eq!(s.image(1).unwrap().0,0);
 let fresh=s.launch(1,1,move|scene,_,_|{assert_eq!(scene.revision(),b);[2.;3]}).unwrap();s.finish_job(fresh).unwrap();assert_eq!(s.image(1).unwrap(),(1,vec![[2.;3];4]));
 }
 #[test]fn resource_limits(){
 let a=SceneRevision{branch:1,topology:1,geometry:1};
 let mut s=Service::new(DerivedScene::new(Bvh::with_binned(vec![],false).unwrap(),a));
 for id in 1..=3{s.configure(id,1,1,1).unwrap();}
 assert!(s.launch(1,17,|_,_,_|[0.;3]).is_err());
 let gate=Arc::new(std::sync::Barrier::new(3));
 let g=gate.clone();let j=s.launch(1,1,move|_,_,_|{g.wait();[1.;3]}).unwrap();
 let g=gate.clone();let k=s.launch(2,1,move|_,_,_|{g.wait();[1.;3]}).unwrap();
 assert_eq!(s.active_jobs(),2);assert!(s.launch(3,1,|_,_,_|[0.;3]).is_err());
 gate.wait();s.finish_job(j).unwrap();s.finish_job(k).unwrap();assert_eq!(s.active_jobs(),0);
 assert!(s.configure(4,2048,2048,1).is_err());
 }
 #[test]fn automatic_maintenance(){
 let a=SceneRevision{branch:1,topology:1,geometry:1};
 let ts:Vec<_>=(0..128).map(|i|Triangle{vertices:[[i as f32*3.,0.,0.],[i as f32*3.+1.,0.,0.],[i as f32*3.,1.,0.]],material:0,object:i}).collect();
 let v=ts[17].vertices;let mut s=Service::new(DerivedScene::new(Bvh::with_binned(ts,false).unwrap(),a));
 assert_eq!(s.maintain(1.5,false).unwrap(),Maintenance::Idle);
 let b=SceneRevision{geometry:2,..a};
 s.apply(ChangeSet{base:a,next:b,edits:vec![VertexEdit{object:17,triangle:17,vertices:v.map(|p|[p[0]+10000.,p[1],p[2]])}]}).unwrap();
 assert_eq!(s.maintain(1.5,false).unwrap(),Maintenance::Started);
 let c=SceneRevision{geometry:3,..a};s.apply(ChangeSet{base:b,next:c,edits:vec![VertexEdit{object:17,triangle:17,vertices:v}]}).unwrap();
 while !s.maintenance.as_ref().unwrap().ready(){std::thread::yield_now()}
 assert_eq!(s.maintain(1.5,false).unwrap(),Maintenance::Discarded);
 assert_eq!(s.maintain(1.5,false).unwrap(),Maintenance::Idle);
 let d=SceneRevision{geometry:4,..a};s.apply(ChangeSet{base:c,next:d,edits:vec![VertexEdit{object:17,triangle:17,vertices:v.map(|p|[p[0]+10000.,p[1],p[2]])}]}).unwrap();
 assert_eq!(s.maintain(1.5,false).unwrap(),Maintenance::Started);
 while !s.maintenance.as_ref().unwrap().ready(){std::thread::yield_now()}
 assert_eq!(s.maintain(1.5,false).unwrap(),Maintenance::Adopted);assert_eq!(s.scene().bvh().quality(1.5).unwrap().ratio,Some(1.));
 }
 #[test]fn lifecycle(){
 let vertices=[[0.,0.,0.],[1.,0.,0.],[0.,1.,0.]];let a=SceneRevision{branch:1,topology:1,geometry:1};
 let mut s=Service::new(DerivedScene::new(Bvh::with_binned(vec![Triangle{vertices,object:1,material:0}],false).unwrap(),a));
 s.configure(1,2,2,1).unwrap();s.configure(2,2,2,1).unwrap();
 let t=s.begin(1,2).unwrap();s.complete(t.ticket,&[[2.;3];4]).unwrap();assert_eq!(s.image(1).unwrap(),(2,vec![[1.;3];4]));
 let t=s.begin(1,2).unwrap();let u=s.begin(2,1).unwrap();s.configure(1,2,2,2).unwrap();assert!(t.cancel.load(Ordering::Acquire));assert!(s.complete(t.ticket,&[[2.;3];4]).is_err());s.complete(u.ticket,&[[1.;3];4]).unwrap();
 let old=s.rebuild(false);let b=SceneRevision{geometry:2,..a};s.apply(ChangeSet{base:a,next:b,edits:vec![VertexEdit{object:1,triangle:0,vertices:vertices.map(|p|[p[0],p[1],2.])}]}).unwrap();
 assert_eq!(s.image(2).unwrap().0,0);while !old.ready(){std::thread::yield_now()}assert!(!s.finish_rebuild(old).unwrap());
 let r=s.rebuild(false);while !r.ready(){std::thread::yield_now()}assert!(s.finish_rebuild(r).unwrap());
 let t=s.begin(1,1).unwrap();assert!(s.cancel(t.ticket));assert!(s.complete(t.ticket,&[[1.;3];4]).is_err());
 }
}
