//! Derived surface identity contract. Material payloads remain upstream.
use std::collections::{BTreeMap,BTreeSet};
use crate::{scene::V,world_adapter::{Adapter,ElementMesh},world_changes::{DerivedScene,SceneRevision}};
pub struct Surface{pub id:String,pub assembly:Option<String>,pub material:String,pub triangles:Vec<[V;3]>}
pub struct Element{pub id:String,pub surfaces:Vec<Surface>}
#[derive(Debug,PartialEq,Eq)]
pub struct SurfaceIdentity{pub element:String,pub surface:String,pub assembly:Option<String>,pub material:String}
pub struct SurfaceMap{pub revision:SceneRevision,materials:Vec<String>,ranges:BTreeMap<u32,Vec<(usize,usize,SurfaceIdentity)>>}
impl SurfaceMap{
 pub fn snapshot(revision:SceneRevision,mut elements:Vec<Element>,mut materials:Vec<String>)->Result<(Self,Adapter,DerivedScene),&'static str>{
 materials.sort();if materials.iter().any(|s|s.is_empty())||materials.windows(2).any(|w|w[0]==w[1]){return Err("invalid material identities")}
 elements.sort_by(|a,b|a.id.cmp(&b.id));let mut ranges=BTreeMap::new();let mut meshes=Vec::new();let mut offset=0;
 for (i,e) in elements.into_iter().enumerate(){
 let object=u32::try_from(i).map_err(|_|"object capacity")?;let mut mesh=ElementMesh{id:e.id.clone(),triangles:Vec::new()};let mut spans=Vec::new();let mut seen=BTreeSet::new();
 for s in e.surfaces{
 if s.id.is_empty()||!seen.insert(s.id.clone())||s.assembly.as_ref().is_some_and(|a|a.is_empty()){return Err("invalid surface identity")}
 let material=u32::try_from(materials.binary_search(&s.material).map_err(|_|"unknown material")?).map_err(|_|"material capacity")?;
 let start=offset;for v in s.triangles{if v.iter().flatten().any(|x|!x.is_finite()){return Err("nonfinite geometry")}mesh.triangles.push((v,material));offset+=1;}
 spans.push((start,offset,SurfaceIdentity{element:e.id.clone(),surface:s.id,assembly:s.assembly,material:s.material}));
 }ranges.insert(object,spans);meshes.push(mesh);
 }
 let (adapter,scene)=Adapter::snapshot(revision,meshes)?;Ok((Self{revision,materials,ranges},adapter,scene))
 }
 pub fn material_id(&self,index:u32)->Option<&str>{self.materials.get(index as usize).map(String::as_str)}
 pub fn surface(&self,object:u32,triangle:usize)->Option<&SurfaceIdentity>{self.ranges.get(&object)?.iter().find(|(a,b,_)|*a<=triangle&&triangle<*b).map(|(_,_,s)|s)}
}
#[cfg(test)]mod tests{use super::*;#[test]fn wall_faces(){
 let v=[[0.,0.,0.],[1.,0.,0.],[0.,1.,0.]];let r=SceneRevision{branch:1,topology:1,geometry:1};
 let face=|id:&str,mat:&str|Surface{id:id.into(),assembly:Some("stud-wall".into()),material:mat.into(),triangles:vec![v]};
 let (map,_,scene)=SurfaceMap::snapshot(r,vec![Element{id:"wall".into(),surfaces:vec![face("inside","paint"),face("outside","brick")]}],vec!["paint".into(),"brick".into()]).unwrap();
 assert_eq!(map.surface(0,1).unwrap().surface,"outside");assert_eq!(map.material_id(scene.bvh().triangles()[0].material),Some("paint"));assert_eq!(map.material_id(scene.bvh().triangles()[1].material),Some("brick"));assert!(map.surface(0,2).is_none());
}}
