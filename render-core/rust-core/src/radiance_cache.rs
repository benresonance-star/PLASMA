//! Bounded derived radiance observations. Not an authoritative scene or a sampling estimator.
use crate::scene::V;
use std::collections::BTreeMap;
#[derive(Clone,Copy,Debug,Default)]pub struct Observation{pub count:u64,pub sum:[f64;3]}
impl Observation{pub fn mean(&self)->Option<[f64;3]>{if self.count==0{None}else{Some(self.sum.map(|x|x/self.count as f64))}}}
use crate::directional_radiance::{Directional,Distribution};
pub struct FrozenGuidance{revision:u64,cell:f32,distributions:BTreeMap<[i32;3],Distribution>}
impl FrozenGuidance{
 pub fn lookup(&self,revision:u64,p:V)->Option<&Distribution>{if revision!=self.revision{return None}let mut k=[0;3];for i in 0..3{let x=(p[i] as f64/self.cell as f64).floor();if !x.is_finite()||x<i32::MIN as f64||x>i32::MAX as f64{return None}k[i]=x as i32;}self.distributions.get(&k)}
 pub fn len(&self)->usize{self.distributions.len()}
}
pub struct LearningCache{spatial:RadianceCache,directions:BTreeMap<[i32;3],Directional>}
impl LearningCache{
 pub fn new(revision:u64,cell:f32,capacity:usize)->Result<Self,&'static str>{Ok(Self{spatial:RadianceCache::new(revision,cell,capacity)?,directions:BTreeMap::new()})}
 /// Record an incoming radiance estimate, not a throughput-weighted pixel contribution.
 pub fn observe(&mut self,revision:u64,p:V,d:V,r:V)->Result<(),&'static str>{
 if revision!=self.spatial.revision{return Err("stale observation")}
 if r.iter().any(|x|!x.is_finite()||*x<0.){return Err("invalid radiance")}
 let k=self.spatial.key(p)?;
 if !self.directions.contains_key(&k)&&self.directions.len()>=self.spatial.capacity{return Err("cache full")}
 let mut h=self.directions.get(&k).cloned().unwrap_or_default();
 let value=0.2722287*r[0] as f64+0.6740818*r[1] as f64+0.0536895*r[2] as f64;
 h.observe(d,value)?;
 self.spatial.observe(revision,p,r)?;
 self.directions.insert(k,h);Ok(())
 }
 pub fn distribution(&self,revision:u64,p:V,min_observations:u64)->Option<Distribution>{
 if self.spatial.lookup(revision,p)?.count<min_observations{return None}
 Some(self.directions.get(&self.spatial.key(p).ok()?)?.freeze())
 }
 pub fn freeze(&self,min_observations:u64)->FrozenGuidance{let distributions=self.directions.iter().filter(|(k,_)|self.spatial.cells.get(*k).map_or(false,|o|o.count>=min_observations.max(1))).map(|(k,d)|(*k,d.freeze())).collect();FrozenGuidance{revision:self.spatial.revision,cell:self.spatial.cell,distributions}}
 pub fn diagnostics(&self)->String{let mut out=String::from("x,y,z,count,red,green,blue,pdf_x,pdf_neg_x,pdf_y,pdf_neg_y,pdf_z,pdf_neg_z\n");for (k,o) in &self.spatial.cells{if let Some(m)=o.mean(){let d=self.directions.get(k).unwrap().freeze();use std::fmt::Write;let _=writeln!(out,"{},{},{},{},{},{},{},{},{},{},{},{},{}",k[0],k[1],k[2],o.count,m[0],m[1],m[2],d.pdf([1.,0.,0.]),d.pdf([-1.,0.,0.]),d.pdf([0.,1.,0.]),d.pdf([0.,-1.,0.]),d.pdf([0.,0.,1.]),d.pdf([0.,0.,-1.]));}}out}
 pub fn reset(&mut self,revision:u64){self.spatial.reset(revision);self.directions.clear();}
}
#[cfg(test)]mod learning_tests{use super::*;#[test]fn observation_and_revision(){let mut c=LearningCache::new(7,1.,1).unwrap();assert!(c.observe(7,[0.;3],[0.;3],[1.;3]).is_err());assert!(c.distribution(7,[0.;3],1).is_none());c.observe(7,[0.;3],[1.,0.,0.],[2.;3]).unwrap();assert!(c.distribution(7,[0.;3],2).is_none());let d=c.distribution(7,[0.;3],1).unwrap();assert!(d.pdf([1.,0.,0.])>d.pdf([-1.,0.,0.]));assert!(c.observe(7,[2.,0.,0.],[1.,0.,0.],[1.;3]).is_err());c.reset(8);assert!(c.distribution(7,[0.;3],1).is_none());}}
pub struct RadianceCache{revision:u64,cell:f32,capacity:usize,cells:BTreeMap<[i32;3],Observation>}
impl RadianceCache{
 pub fn new(revision:u64,cell:f32,capacity:usize)->Result<Self,&'static str>{if !cell.is_finite()||cell<=0.||capacity==0||capacity>1_000_000{return Err("invalid cache configuration")}Ok(Self{revision,cell,capacity,cells:BTreeMap::new()})}
 fn key(&self,p:V)->Result<[i32;3],&'static str>{let mut k=[0;3];for i in 0..3{let x=(p[i] as f64/self.cell as f64).floor();if !x.is_finite()||x<i32::MIN as f64||x>i32::MAX as f64{return Err("invalid position")}k[i]=x as i32;}Ok(k)}
 pub fn observe(&mut self,revision:u64,p:V,r:V)->Result<(),&'static str>{if revision!=self.revision{return Err("stale observation")}if r.iter().any(|x|!x.is_finite()||*x<0.){return Err("invalid radiance")}let k=self.key(p)?;if !self.cells.contains_key(&k)&&self.cells.len()>=self.capacity{return Err("cache full")}let a=self.cells.entry(k).or_default();a.count=a.count.checked_add(1).ok_or("count overflow")?;for i in 0..3{a.sum[i]+=r[i] as f64;}Ok(())}
 pub fn lookup(&self,revision:u64,p:V)->Option<Observation>{if revision!=self.revision{return None}self.cells.get(&self.key(p).ok()?).copied()}
 pub fn reset(&mut self,revision:u64){self.cells.clear();self.revision=revision;}
 pub fn len(&self)->usize{self.cells.len()}
}
#[cfg(test)]mod tests{use super::*;#[test]fn bounded_revision_and_negative_cells(){let mut c=RadianceCache::new(1,1.,2).unwrap();c.observe(1,[-0.1,0.,0.],[1.,2.,3.]).unwrap();c.observe(1,[-0.9,0.,0.],[3.,4.,5.]).unwrap();assert_eq!(c.lookup(1,[-0.5,0.,0.]).unwrap().mean(),Some([2.,3.,4.]));c.observe(1,[0.,0.,0.],[0.;3]).unwrap();assert!(c.observe(1,[2.,0.,0.],[1.;3]).is_err());assert!(c.observe(2,[0.;3],[1.;3]).is_err());c.reset(2);assert_eq!(c.len(),0);assert!(c.lookup(1,[0.;3]).is_none());}}

#[cfg(test)]mod frozen_tests{use super::*;#[test]fn immutable_epoch(){let mut c=LearningCache::new(1,0.5,4).unwrap();c.observe(1,[0.;3],[1.,0.,0.],[1.;3]).unwrap();assert_eq!(c.freeze(2).len(),0);let f=c.freeze(1);let pdf=f.lookup(1,[0.;3]).unwrap().pdf([1.,0.,0.]);c.observe(1,[0.;3],[-1.,0.,0.],[100.;3]).unwrap();assert_eq!(f.lookup(1,[0.;3]).unwrap().pdf([1.,0.,0.]),pdf);c.reset(2);assert!(f.lookup(2,[0.;3]).is_none());}}
