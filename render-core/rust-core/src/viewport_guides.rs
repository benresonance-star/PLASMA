//! Primary-ray guides for viewport display filtering.
use crate::{denoise::Guide,scene::V,viewport_camera::Camera,world_changes::DerivedScene};
pub fn guides(scene:&DerivedScene,camera:&Camera,w:usize,h:usize,albedo:impl Fn(u32)->Option<V>,variance:&[f32])->Result<Vec<Guide>,&'static str>{
 Ok(guides_with_ids(scene,camera,w,h,albedo,variance)?.0)
}
pub fn guides_with_ids(scene:&DerivedScene,camera:&Camera,w:usize,h:usize,albedo:impl Fn(u32)->Option<V>,variance:&[f32])->Result<(Vec<Guide>,Vec<Option<(u32,u32)>>),&'static str>{
 let n=w.checked_mul(h).ok_or("invalid extent")?;if n==0||n>4194304||variance.len()!=n||variance.iter().any(|x|!x.is_finite()||*x<0.){return Err("invalid guides")}
 let mut out=Vec::with_capacity(n);let mut ids=Vec::with_capacity(n);
 for i in 0..n{let (o,d)=camera.ray(w,h,(i%w)as f32+0.5,(i/w)as f32+0.5)?;
 let (normal,albedo,depth)=match scene.bvh().intersect(o,d,0.001,1e9){Some(hit)=>{ids.push(Some((hit.object,hit.material)));let c=albedo(hit.material).ok_or("unknown material")?;if c.iter().any(|x|!x.is_finite()||*x<0.){return Err("invalid albedo")} (if hit.front{hit.normal}else{hit.normal.map(|x|-x)},c,hit.t)},None=>{ids.push(None);([0.;3],[0.;3],1e9)}};
 out.push(Guide{normal,albedo,depth,variance:variance[i]});
 }Ok((out,ids))
}
#[cfg(test)]mod tests{use super::*;use crate::{bvh::Bvh,triangle::Triangle,world_changes::SceneRevision,viewport_camera::Projection};
 #[test]fn primary_guides(){let t=Triangle{vertices:[[-2.,-2.,0.],[2.,-2.,0.],[0.,2.,0.]],material:7,object:1};let s=DerivedScene::new(Bvh::with_binned(vec![t],false).unwrap(),SceneRevision{branch:1,topology:1,geometry:1});let c=Camera::new([0.,0.,4.],[0.;3],[0.,1.,0.],Projection::Perspective{vertical_fov:60.}).unwrap();let g=guides(&s,&c,1,1,|m|if m==7{Some([0.3;3])}else{None},&[0.1]).unwrap();assert_eq!(g[0].depth,4.);assert_eq!(g[0].normal,[0.,0.,1.]);assert_eq!(g[0].albedo,[0.3;3]);assert!(guides(&s,&c,1,1,|_|None,&[0.1]).is_err());}}
