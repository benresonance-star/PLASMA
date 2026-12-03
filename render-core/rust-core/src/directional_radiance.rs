//! Equal-solid-angle directional histogram, frozen before sampling.
use crate::scene::V;
const N:usize=32;
const TAU:f32=std::f32::consts::TAU;
#[derive(Clone,Debug)]pub struct Directional{sum:[f64;N],count:[u64;N]}
impl Default for Directional{fn default()->Self{Self{sum:[0.;N],count:[0;N]}}}
fn bin(d:V)->Option<usize>{let l=d.iter().map(|x|x*x).sum::<f32>();if !l.is_finite()||(l-1.).abs()>1e-3{return None}let y=((d[1].clamp(-1.,1.)+1.)*2.).floor().min(3.) as usize;let a=d[2].atan2(d[0]).rem_euclid(TAU);Some(y*8+((a/TAU*8.).floor() as usize).min(7))}
impl Directional{
 pub fn observe(&mut self,d:V,value:f64)->Result<(),&'static str>{let i=bin(d).ok_or("invalid direction")?;if !value.is_finite()||value<0.{return Err("invalid observation")}let s=self.sum[i]+value;if !s.is_finite(){return Err("overflow")}self.count[i]=self.count[i].checked_add(1).ok_or("count overflow")?;self.sum[i]=s;Ok(())}
 pub fn freeze(&self)->Distribution{let mut w=[0.;N];for i in 0..N{if self.count[i]>0{w[i]=self.sum[i]/self.count[i] as f64;}}let max=w.iter().copied().fold(0.,f64::max);if max>0.{for x in &mut w{*x/=max;}}let total=w.iter().sum::<f64>();for x in &mut w{*x=if total>0.{0.9* *x/total+0.1/N as f64}else{1./N as f64};}Distribution{w}}
}
pub struct Distribution{w:[f64;N]}
impl Distribution{
 pub fn pdf(&self,d:V)->f64{bin(d).map_or(0.,|i|self.w[i]*N as f64/(4.*std::f64::consts::PI))}
 pub fn sample(&self,choice:f64,u:f32,v:f32)->Option<V>{if !(0.0..1.0).contains(&choice)||!(0.0..1.0).contains(&u)||!(0.0..1.0).contains(&v){return None}let mut x=choice;let mut i=N-1;for j in 0..N{if x<self.w[j]{i=j;break}x-=self.w[j];}let y=-1.+(i/8) as f32*0.5+u*0.5;let a=TAU*((i%8) as f32+v)/8.;let r=(1.-y*y).max(0.).sqrt();Some([r*a.cos(),y,r*a.sin()])}
}
#[cfg(test)]mod tests{use super::*;#[test]fn distribution(){let mut h=Directional::default();assert!((h.freeze().pdf([1.,0.,0.])-1./(4.*std::f64::consts::PI)).abs()<1e-12);h.observe([1.,0.,0.],10.).unwrap();let d=h.freeze();assert!(d.pdf([1.,0.,0.])>d.pdf([-1.,0.,0.]));assert!(d.pdf([-1.,0.,0.])>0.);assert!((d.w.iter().sum::<f64>()-1.).abs()<1e-12);for i in 0..100{assert!(d.pdf(d.sample((i as f64+0.5)/100.,0.5,0.5).unwrap())>0.);}}}
