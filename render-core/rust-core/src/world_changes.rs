//! Derived renderer change-set boundary. Authoritative coordinates are supplied by caller.
use crate::{bvh::{Bvh,RefitStats},scene::V};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SceneRevision{pub branch:u64,pub topology:u64,pub geometry:u64}
pub struct VertexEdit{pub object:u32,pub triangle:usize,pub vertices:[V;3]}
pub struct ChangeSet{pub base:SceneRevision,pub next:SceneRevision,pub edits:Vec<VertexEdit>}
#[derive(Clone)]
pub struct DerivedScene{bvh:Bvh,revision:SceneRevision}
impl DerivedScene{
 pub fn new(bvh:Bvh,revision:SceneRevision)->Self{Self{bvh,revision}}
 pub fn revision(&self)->SceneRevision{self.revision}
 pub fn bvh(&self)->&Bvh{&self.bvh}
 pub(crate) fn replace_acceleration(&mut self,revision:SceneRevision,bvh:Bvh)->bool{
 if revision!=self.revision{return false}
 let a=self.bvh.triangles();let b=bvh.triangles();
 if a.len()!=b.len()||a.iter().zip(b.iter()).any(|(a,b)|a.vertices!=b.vertices||a.object!=b.object||a.material!=b.material){return false}
 self.bvh=bvh;true
 }
 pub fn apply(&mut self,change:ChangeSet)->Result<RefitStats,&'static str>{
 if change.base!=self.revision{return Err("stale base revision")}
 if change.next.branch!=change.base.branch||change.next.topology!=change.base.topology{return Err("snapshot rebuild required")}
 if change.next.geometry<=change.base.geometry{return Err("nonmonotonic event revision")}
 let mut edits=Vec::with_capacity(change.edits.len());
 for e in change.edits{
 if !self.bvh.object_triangles(e.object).is_some_and(|ids|ids.binary_search(&e.triangle).is_ok()){return Err("triangle ownership mismatch")}
 edits.push((e.triangle,e.vertices));
 }
 let stats=self.bvh.refit_sparse(&edits)?;
 self.revision=change.next;Ok(stats)
 }
}
#[cfg(test)]mod tests{
 use super::*;use crate::triangle::Triangle;
 #[test]fn revisioned_edit_and_undo(){
 let v=[[0.,0.,0.],[1.,0.,0.],[0.,1.,0.]];
 let a=SceneRevision{branch:1,topology:1,geometry:1};
 let b=SceneRevision{geometry:2,..a};let c=SceneRevision{geometry:3,..a};
 let mut scene=DerivedScene::new(Bvh::with_binned(vec![Triangle{vertices:v,material:0,object:42}],false).unwrap(),a);
 let moved=v.map(|p|[p[0],p[1],p[2]+2.]);
 let edit=|object,vertices|VertexEdit{object,triangle:0,vertices};
 assert!(scene.apply(ChangeSet{base:a,next:b,edits:vec![edit(99,moved)]}).is_err());
 assert_eq!(scene.revision(),a);
 scene.apply(ChangeSet{base:a,next:b,edits:vec![edit(42,moved)]}).unwrap();
 assert!(scene.apply(ChangeSet{base:a,next:b,edits:vec![]}).is_err());
 assert_eq!(scene.bvh().intersect([0.2,0.2,4.],[0.,0.,-1.],0.001,10.).unwrap().t,2.);
 scene.apply(ChangeSet{base:b,next:c,edits:vec![edit(42,v)]}).unwrap();
 assert_eq!(scene.bvh().intersect([0.2,0.2,4.],[0.,0.,-1.],0.001,10.).unwrap().t,4.);
 assert!(scene.apply(ChangeSet{base:c,next:SceneRevision{branch:2,geometry:4,..c},edits:vec![]}).is_err());
 assert_eq!(scene.revision(),c);
 }
}
