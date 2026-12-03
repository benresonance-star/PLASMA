//! Camera rays for host viewport sampling; world coordinates, Y-up by convention.
use crate::scene::V;
#[derive(Clone,Copy)]pub enum Projection{Perspective{vertical_fov:f32},Orthographic{height:f32}}
pub struct Camera{eye:V,forward:V,right:V,up:V,projection:Projection}
fn dot(a:V,b:V)->f32{a.iter().zip(b).map(|(x,y)|x*y).sum()}
fn unit(v:V)->Result<V,&'static str>{let n=dot(v,v).sqrt();if !n.is_finite()||n<1e-6{return Err("invalid camera basis")}Ok(v.map(|x|x/n))}
fn cross(a:V,b:V)->V{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
impl Camera{
 pub fn new(eye:V,target:V,up:V,projection:Projection)->Result<Self,&'static str>{
 if eye.iter().chain(target.iter()).chain(up.iter()).any(|x|!x.is_finite()){return Err("nonfinite camera")}
 match projection{Projection::Perspective{vertical_fov} if vertical_fov.is_finite()&&vertical_fov>0.&&vertical_fov<179.=>{},Projection::Orthographic{height} if height.is_finite()&&height>0.=>{},_=>return Err("invalid projection")}
 let forward=unit(std::array::from_fn(|i|target[i]-eye[i]))?;let right=unit(cross(forward,up))?;let up=unit(cross(right,forward))?;Ok(Self{eye,forward,right,up,projection})
 }
 pub fn ray(&self,w:usize,h:usize,x:f32,y:f32)->Result<(V,V),&'static str>{
 if w==0||h==0||!x.is_finite()||!y.is_finite()||x<0.||y<0.||x>w as f32||y>h as f32{return Err("invalid pixel")}
 let u=(2.*x/w as f32-1.)*w as f32/h as f32;let v=1.-2.*y/h as f32;
 match self.projection{Projection::Perspective{vertical_fov}=>{let s=(vertical_fov.to_radians()*0.5).tan();Ok((self.eye,unit(std::array::from_fn(|i|self.forward[i]+s*(u*self.right[i]+v*self.up[i])))?))},Projection::Orthographic{height}=>Ok((std::array::from_fn(|i|self.eye[i]+height*0.5*(u*self.right[i]+v*self.up[i])),self.forward))}
 }
}
#[cfg(test)]mod tests{use super::*;#[test]fn projection(){let c=Camera::new([0.,0.,5.],[0.;3],[0.,1.,0.],Projection::Perspective{vertical_fov:60.}).unwrap();assert_eq!(c.ray(200,100,100.,50.).unwrap().1,[0.,0.,-1.]);let c=Camera::new([0.,0.,5.],[0.;3],[0.,1.,0.],Projection::Orthographic{height:2.}).unwrap();assert_eq!(c.ray(200,100,200.,0.).unwrap(),([2.,1.,5.],[0.,0.,-1.]));assert!(Camera::new([0.;3],[0.;3],[0.,1.,0.],Projection::Orthographic{height:2.}).is_err());}}
