use crate::scene::{V,dot,add,scale,normalize};
pub fn cross(a:V,b:V)->V{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
fn sub(a:V,b:V)->V{add(a,scale(b,-1.))}
#[derive(Clone,Copy,Debug)]
pub struct Triangle{pub vertices:[V;3],pub material:u32,pub object:u32}
#[derive(Clone,Copy,Debug)]
pub struct TriangleHit{pub t:f32,pub barycentric:V,pub normal:V,pub front:bool,pub material:u32,pub object:u32}
impl Triangle{
 pub fn intersect(&self,o:V,d:V,t_min:f32,t_max:f32)->Option<TriangleHit>{
 let [a,b,c]=self.vertices;let e1=sub(b,a);let e2=sub(c,a);
 let p=cross(d,e2);let det=dot(e1,p);
 if !det.is_finite()||det.abs()<1e-8{return None}
 let inv=1./det;let s=sub(o,a);let u=dot(s,p)*inv;
 if !(0.0..=1.0).contains(&u){return None}
 let q=cross(s,e1);let v=dot(d,q)*inv;
 if v<0.||u+v>1.{return None}
 let t=dot(e2,q)*inv;if !t.is_finite()||t<t_min||t>t_max{return None}
 let normal=normalize(cross(e1,e2));
 Some(TriangleHit{t,barycentric:[1.-u-v,u,v],normal,front:dot(normal,d)<0.,material:self.material,object:self.object})
 }
 pub fn bounds(&self)->(V,V){(std::array::from_fn(|i|self.vertices.iter().map(|v|v[i]).fold(f32::INFINITY,f32::min)),std::array::from_fn(|i|self.vertices.iter().map(|v|v[i]).fold(f32::NEG_INFINITY,f32::max)))}
}
#[cfg(test)]
mod tests{
 use super::*;
 fn tri()->Triangle{Triangle{vertices:[[0.,0.,0.],[1.,0.,0.],[0.,1.,0.]],material:7,object:42}}
 #[test]fn front(){let h=tri().intersect([0.25,0.25,1.],[0.,0.,-1.],0.001,10.).unwrap();assert_eq!(h.t,1.);assert_eq!(h.barycentric,[0.5,0.25,0.25]);assert!(h.front);assert_eq!(h.object,42);}
 #[test]fn back(){assert!(!tri().intersect([0.25,0.25,-1.],[0.,0.,1.],0.001,10.).unwrap().front);}
 #[test]fn miss(){assert!(tri().intersect([1.,1.,1.],[0.,0.,-1.],0.001,10.).is_none());}
 #[test]fn parallel(){assert!(tri().intersect([0.,0.,1.],[1.,0.,0.],0.001,10.).is_none());}
 #[test]fn clipped(){assert!(tri().intersect([0.25,0.25,1.],[0.,0.,-1.],0.001,0.5).is_none());}
 #[test]fn degenerate(){let mut t=tri();t.vertices[2]=t.vertices[1];assert!(t.intersect([0.25,0.25,1.],[0.,0.,-1.],0.001,10.).is_none());}
}
