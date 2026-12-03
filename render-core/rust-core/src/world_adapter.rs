//! Renderer-side boundary for tessellated world snapshots. Not an authoritative model.
use std::collections::BTreeMap;
use crate::{bvh::Bvh,triangle::Triangle,scene::V,world_changes::{DerivedScene,SceneRevision,ChangeSet,VertexEdit}};
pub struct ElementMesh{pub id:String,pub triangles:Vec<([V;3],u32)>}
pub struct Adapter{ids:BTreeMap<String,(u32,usize,usize)>,branch:u64,topology:u64}
pub struct ElementUpdate{pub id:String,pub vertices:Vec<[V;3]>}
impl Adapter{
 pub fn snapshot(revision:SceneRevision,mut elements:Vec<ElementMesh>)->Result<(Self,DerivedScene),&'static str>{
 elements.sort_by(|a,b|a.id.cmp(&b.id));let mut ids=BTreeMap::new();let mut ts=Vec::new();
 for (i,e) in elements.into_iter().enumerate(){
 if e.id.is_empty()||ids.contains_key(&e.id){return Err("invalid element identity")}
 let object=u32::try_from(i).map_err(|_|"object capacity")?;let start=ts.len();
 for (vertices,material) in e.triangles{ts.push(Triangle{vertices,material,object});}
 ids.insert(e.id,(object,start,ts.len()-start));
 }
 Ok((Self{ids,branch:revision.branch,topology:revision.topology},DerivedScene::new(Bvh::with_binned(ts,false)?,revision)))
 }
 pub fn change(&self,base:SceneRevision,next:SceneRevision,id:&str,vertices:Vec<[V;3]>)->Result<ChangeSet,&'static str>{
 if base.branch!=self.branch||base.topology!=self.topology||next.branch!=base.branch||next.topology!=base.topology{return Err("snapshot rebuild required")}
 let &(object,start,count)=self.ids.get(id).ok_or("unknown element")?;
 if vertices.len()!=count{return Err("topology rebuild required")}
 Ok(ChangeSet{base,next,edits:vertices.into_iter().enumerate().map(|(i,vertices)|VertexEdit{object,triangle:start+i,vertices}).collect()})
 }
 /// Caller must certify unchanged tessellation correspondence via topology revision.
 pub fn transaction(&self,base:SceneRevision,next:SceneRevision,updates:Vec<ElementUpdate>)->Result<ChangeSet,&'static str>{
 if base.branch!=self.branch||base.topology!=self.topology||next.branch!=base.branch||next.topology!=base.topology||next.geometry<=base.geometry{return Err("invalid transaction revision")}
 let mut seen=std::collections::BTreeSet::new();let mut edits=Vec::new();
 for u in updates{if !seen.insert(u.id.clone()){return Err("duplicate element update")}
 if u.vertices.iter().flatten().flatten().any(|v|!v.is_finite()){return Err("nonfinite geometry")}
 edits.extend(self.change(base,next,&u.id,u.vertices)?.edits);}
 Ok(ChangeSet{base,next,edits})
 }
 pub fn element_id(&self,object:u32)->Option<&str>{self.ids.iter().find(|(_,v)|v.0==object).map(|(id,_)|id.as_str())}
}
#[cfg(test)]mod tests{use super::*;#[test]fn absolute_edit_undo(){
 let a=SceneRevision{branch:1,topology:1,geometry:1};let b=SceneRevision{geometry:2,..a};let c=SceneRevision{geometry:3,..a};
 let v=[[0.,0.,0.],[1.,0.,0.],[0.,1.,0.]];
 let (adapter,mut scene)=Adapter::snapshot(a,vec![ElementMesh{id:"wall-uuid".into(),triangles:vec![(v,0)]}]).unwrap();
 assert!(adapter.change(a,b,"unknown",vec![v]).is_err());
 scene.apply(adapter.change(a,b,"wall-uuid",vec![v.map(|p|[p[0],p[1],2.])]).unwrap()).unwrap();
 assert_eq!(scene.bvh().intersect([0.2,0.2,4.],[0.,0.,-1.],0.001,10.).unwrap().t,2.);
 scene.apply(adapter.change(b,c,"wall-uuid",vec![v]).unwrap()).unwrap();
 assert_eq!(scene.bvh().intersect([0.2,0.2,4.],[0.,0.,-1.],0.001,10.).unwrap().t,4.);
 assert_eq!(adapter.element_id(0),Some("wall-uuid"));
 assert!(adapter.transaction(c,SceneRevision{topology:2,geometry:4,..c},vec![]).is_err());
 assert!(adapter.transaction(c,SceneRevision{geometry:4,..c},vec![ElementUpdate{id:"wall-uuid".into(),vertices:vec![v]},ElementUpdate{id:"wall-uuid".into(),vertices:vec![v]}]).is_err());
}}
