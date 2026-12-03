//! Area-weighted rectangular sky sampling aids; never emit light.
use crate::scene::{V,add,scale,dot,normalize};
fn cross(a:V,b:V)->V{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
#[derive(Clone,Debug)]pub struct Portal{origin:V,u:V,v:V,n:V,area:f32}
impl Portal{
 pub fn new(origin:V,u:V,v:V)->Result<Self,&'static str>{if origin.iter().chain(u.iter()).chain(v.iter()).any(|x|!x.is_finite()){return Err("nonfinite portal")}let c=cross(u,v);let area=dot(c,c).sqrt();if !area.is_finite()||area<1e-6||dot(u,v).abs()>1e-5*dot(u,u).sqrt()*dot(v,v).sqrt(){return Err("invalid rectangle")}Ok(Self{origin,u,v,n:scale(c,1./area),area})}
 fn pdf(&self,o:V,d:V)->f32{let cos=dot(self.n,d);if cos.abs()<1e-7{return 0.}let t=dot(self.n,add(self.origin,scale(o,-1.)))/cos;if t<=0.{return 0.}let p=add(add(o,scale(d,t)),scale(self.origin,-1.));let u=dot(p,self.u)/dot(self.u,self.u);let v=dot(p,self.v)/dot(self.v,self.v);if !(0.0..=1.0).contains(&u)||!(0.0..=1.0).contains(&v){return 0.}t*t/(self.area*cos.abs())}
}
pub struct PortalSet{portals:Vec<Portal>,area:f32}
impl PortalSet{
 pub fn new(portals:Vec<Portal>)->Result<Self,&'static str>{let area=portals.iter().map(|p|p.area).sum::<f32>();if area<=0.||!area.is_finite(){return Err("invalid portal set")}Ok(Self{portals,area})}
 /// Heuristic only: projected solid angle proxy, with conventional sampling retained.
 pub fn guidance_weight(&self,o:V,n:V)->f32{
 let mut score=0.;
 for p in &self.portals{let center=add(p.origin,scale(add(p.u,p.v),0.5));let delta=add(center,scale(o,-1.));let d2=dot(delta,delta);if d2<=1e-8{continue}let d=scale(delta,1./d2.sqrt());score+=dot(n,d).max(0.)*dot(p.n,d).abs()*p.area/d2;}
 (score/(1.+score)*0.5).clamp(0.,0.5)
 }
 pub fn pdf(&self,o:V,d:V)->f32{self.portals.iter().map(|p|p.area/self.area*p.pdf(o,d)).sum()}
 pub fn sample(&self,o:V,choice:f32,u:f32,v:f32)->V{let mut x=choice*self.area;let mut p=self.portals.last().unwrap();for q in &self.portals{if x<q.area{p=q;break}x-=q.area;}normalize(add(add(add(p.origin,scale(p.u,u)),scale(p.v,v)),scale(o,-1.)))}
}
#[cfg(test)]mod tests{use super::*;#[test]fn mixture(){let p=Portal::new([0.,-1.,-1.],[0.,2.,0.],[0.,0.,2.]).unwrap();let s=PortalSet::new(vec![p.clone(),p]).unwrap();assert!((s.pdf([2.,0.,0.],[-1.,0.,0.])-1.).abs()<1e-6);assert_eq!(s.sample([2.,0.,0.],0.8,0.5,0.5),[-1.,0.,0.]);assert_eq!(s.pdf([2.,0.,0.],[1.,0.,0.]),0.);}}
