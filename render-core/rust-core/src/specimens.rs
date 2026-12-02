use crate::{scene::V,triangle::Triangle};
fn grid(f:impl Fn(f32,f32)->V,nu:usize,nv:usize,material:u32,object:u32)->Vec<Triangle>{
 let mut out=Vec::new();
 for j in 0..nv{for i in 0..nu{
 let p=|x:usize,y:usize|f(x as f32/nu as f32,y as f32/nv as f32);
 let a=p(i,j);let b=p(i+1,j);let c=p(i+1,j+1);let d=p(i,j+1);
 for vertices in [[a,b,c],[a,c,d]]{out.push(Triangle{vertices,material,object});}
 }}out
}
pub fn ribbon(m:u32,id:u32)->Vec<Triangle>{
 let p=|i:usize,j:usize,side:f32|{let x=2.*i as f32/256.-1.;let slope=1.2*(4.*x).cos();let d=0.018*side/(1.+slope*slope).sqrt();[x-slope*d,0.3*(4.*x).sin()+d,j as f32/16.-0.5]};
 let mut out=Vec::new();
 let mut q=|a,b,c,d|{for vertices in [[a,b,c],[a,c,d]]{out.push(Triangle{vertices,material:m,object:id});}};
 for i in 0..256{for j in 0..16{
 q(p(i,j,1.),p(i,j+1,1.),p(i+1,j+1,1.),p(i+1,j,1.));
 q(p(i,j,-1.),p(i+1,j,-1.),p(i+1,j+1,-1.),p(i,j+1,-1.));
 }}
 for i in 0..256{
 q(p(i,0,1.),p(i+1,0,1.),p(i+1,0,-1.),p(i,0,-1.));
 q(p(i,16,1.),p(i,16,-1.),p(i+1,16,-1.),p(i+1,16,1.));
 }
 for j in 0..16{
 q(p(0,j,1.),p(0,j,-1.),p(0,j+1,-1.),p(0,j+1,1.));
 q(p(256,j,1.),p(256,j+1,1.),p(256,j+1,-1.),p(256,j,-1.));
 }out
}
pub fn leaf(m:u32,id:u32)->Vec<Triangle>{grid(|u,v|{let w=0.35*(std::f32::consts::PI*(0.01+0.98*u)).sin();let x=(2.*v-1.)*w;[x,0.12*(1.-x.abs()/w)+0.15*u*u,u]},48,16,m,id)}
pub fn wedge(m:u32,id:u32)->Vec<Triangle>{
 let p=[[0.,0.,0.],[1.,0.,0.],[1.,0.,0.5],[0.,0.,0.5],[0.,0.02,0.],[1.,0.35,0.],[1.,0.35,0.5],[0.,0.02,0.5]];
 [[0,1,2,3],[4,7,6,5],[0,4,5,1],[1,5,6,2],[2,6,7,3],[3,7,4,0]].into_iter().flat_map(|[a,b,c,d]|[[a,b,c],[a,c,d]].map(|ix|Triangle{vertices:ix.map(|i|p[i]),material:m,object:id})).collect()
}
pub fn recessed(m:u32,id:u32)->Vec<Triangle>{grid(|u,v|{let x=2.*u-1.;let z=2.*v-1.;let depth=(1.-(x.abs().max(z.abs())-0.25).max(0.)*8.).clamp(0.,1.);[x,-0.2*depth,z]},64,64,m,id)}
#[cfg(test)]mod tests{use super::*;use crate::triangle::cross;use crate::scene::{add,scale,dot};#[test]fn valid(){for mesh in [ribbon(1,2),leaf(1,2),wedge(1,2),recessed(1,2)]{assert!(!mesh.is_empty());for t in mesh{let[a,b,c]=t.vertices;let n=cross(add(b,scale(a,-1.)),add(c,scale(a,-1.)));assert!(dot(n,n)>0.);assert_eq!(t.material,1);assert_eq!(t.object,2);}}}}
