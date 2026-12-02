//! Renderer-side boundary for tessellated world snapshots. Not an authoritative model.
use std::collections::BTreeMap;
use crate::{bvh::Bvh,triangle::Triangle,scene::V,world_changes::{DerivedScene,SceneRevision,ChangeSet,VertexEdit}};
pub struct ElementMesh{pub id:String,pub triangles:Vec<([V;3],u32)>}
pub struct Adapter{ids:BTreeMap<String,(u32,usize,usize)>}
impl Adapter{
 pub fn snapshot(revision:SceneRevision,mut elements:Vec<ElementMesh>)->Result<(Self,DerivedScene),&'static str>{
 elements.sort_by(|a,b|a.id.cmp(&b.id));let mut ids=BTreeMap::new();let mut ts=Vec::new();
 for (i,e) in elements.into_iter().enumerate(){
 if e.id.is_empty()||ids.contains_key(&e.id){return Err("invalid element identity")}
 let object=u32::try_from(i).map_err(|_|"object capacity")?;let start=ts.len();
 for (vertices,material) in e.triangles{ts.push(Triangle{vertices,material,object});}
 ids.insert(e.id,(object,start,ts.len()-start));
 }
 Ok((Self{ids},DerivedScene::new(Bvh::with_binned(ts,false)?,revision)))
 }
 pub fn change(&self,base:SceneRevision,next:SceneRevision,id:&str,vertices:Vec<[V;3]>)->Result<ChangeSet,&'static str>{
 let &(object,start,count)=self.ids.get(id).ok_or("unknown element")?;
 if vertices.len()!=count{return Err("topology rebuild required")}
 Ok(ChangeSet{base,next,edits:vertices.into_iter().enumerate().map(|(i,vertices)|VertexEdit{object,triangle:start+i,vertices}).collect()})
 }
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
}}
