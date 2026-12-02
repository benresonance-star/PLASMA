//! Cornell analytic scene, ported from R05F.16f WGSL mode 0.
pub type V=[f32;3];
pub fn dot(a:V,b:V)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn add(a:V,b:V)->V{std::array::from_fn(|i|a[i]+b[i])}
pub fn scale(a:V,s:f32)->V{a.map(|x|x*s)}
pub fn normalize(a:V)->V{scale(a,1.0/dot(a,a).sqrt())}
#[derive(Clone,Copy,Debug)]
pub struct Hit{pub t:f32,pub n:V,pub ng:V,pub c:V,pub e:f32,pub m:u32}
pub fn cornell(o:V,v:V)->Hit{
 let mut h=Hit{t:1e9,n:[0.;3],ng:[0.;3],c:[0.;3],e:0.,m:0};
 let walls=[(1,0.,1.,[0.75;3]),(1,2.,-1.,[0.75;3]),(0,-1.,1.,[0.75,0.08,0.06]),(0,1.,-1.,[0.08,0.65,0.12]),(2,-1.,1.,[0.75;3])];
 for (i,(k,q,sign,c)) in walls.into_iter().enumerate(){
  if v[k].abs()<=1e-5{continue}
  let t=(q-o[k])/v[k];let a=add(o,scale(v,t));
  if t>0.001&&t<h.t&&a[0].abs()<=1.001&&a[1]>=-0.001&&a[1]<=2.001&&a[2].abs()<=1.001{
   let mut n=[0.;3];n[k]=sign;
   h=Hit{t,n,ng:n,c,e:if i==1&&a[0].abs()<0.35&&a[2].abs()<0.35{12.}else{0.},m:0};
  }
 }
 for (lo,hi) in [([-0.75,0.,-0.15],[-0.15,0.65,0.5]),([0.15,0.,-0.65],[0.75,1.25,0.]) ]{
  for k in 0..3{for side in 0..2{
   if v[k].abs()<=1e-5{continue}
   let t=((if side==0{lo[k]}else{hi[k]})-o[k])/v[k];let a=add(o,scale(v,t));
   if t>0.001&&t<h.t&&(0..3).all(|i|a[i]>=lo[i]-0.001&&a[i]<=hi[i]+0.001){
    let mut n=[0.;3];n[k]=if side==0{-1.}else{1.};h=Hit{t,n,ng:n,c:[0.75;3],e:0.,m:0};
   }
  }}
 }
 h
}
pub fn camera(uv:[f32;2])->(V,V){([0.,1.,3.4],normalize([uv[0]*0.39,-uv[1]*0.39,-1.]))}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn center(){let(o,v)=camera([0.,0.]);let h=cornell(o,v);assert!((h.t-4.4).abs()<1e-5);assert_eq!(h.n,[0.,0.,1.]);}
 #[test]fn emitter(){let h=cornell([0.,1.,0.],[0.,1.,0.]);assert_eq!(h.e,12.);assert_eq!(h.t,1.);}
 #[test]fn box_top(){let h=cornell([-0.4,1.,0.2],[0.,-1.,0.]);assert!((h.t-0.35).abs()<1e-6);assert_eq!(h.n,[0.,1.,0.]);}
 #[test]fn open_front(){assert_eq!(cornell([0.,1.,0.],[0.,0.,1.]).t,1e9);}
}
