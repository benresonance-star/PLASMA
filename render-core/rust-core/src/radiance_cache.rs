//! Bounded derived radiance observations. Not an authoritative scene or a sampling estimator.
use crate::scene::V;
use std::collections::BTreeMap;
#[derive(Clone,Copy,Debug,Default)]pub struct Observation{pub count:u64,pub sum:[f64;3]}
impl Observation{pub fn mean(&self)->Option<[f64;3]>{if self.count==0{None}else{Some(self.sum.map(|x|x/self.count as f64))}}}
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
