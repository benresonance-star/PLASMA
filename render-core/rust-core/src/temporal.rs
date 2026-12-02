//! Conservative temporal history validation; motion maps current pixels to previous pixels.
use crate::scene::V;
#[derive(Clone,Copy,Debug)]
pub struct Surface {pub object:u64,pub material:u64,pub depth:f32,pub normal:V}
#[derive(Clone,Copy,Debug)]
pub struct History {pub surface:Surface,pub radiance:V,pub samples:u32}
#[derive(Clone,Copy,Debug)]
pub struct Policy {pub depth_abs:f32,pub depth_rel:f32,pub normal_cos:f32,pub max_history:u32}
impl Default for Policy{fn default()->Self{Self{depth_abs:0.002,depth_rel:0.01,normal_cos:0.98,max_history:16}}}
fn valid(s:Surface)->bool{s.object!=0&&s.depth.is_finite()&&s.depth>0.&&s.normal.iter().all(|x|x.is_finite())&&(crate::scene::dot(s.normal,s.normal)-1.).abs()<0.01}
pub fn compatible(now:Surface,old:Surface,expected_previous_depth:f32,p:Policy)->bool{
 valid(now)&&valid(old)&&expected_previous_depth.is_finite()&&expected_previous_depth>0.&&now.object==old.object&&now.material==old.material&&
 (old.depth-expected_previous_depth).abs()<=p.depth_abs+p.depth_rel*expected_previous_depth&&crate::scene::dot(now.normal,old.normal)>=p.normal_cos
}
pub fn reproject(x:u32,y:u32,motion:[f32;2],width:u32,height:u32)->Option<usize>{
 let px=(x as f32+motion[0]).round();let py=(y as f32+motion[1]).round();
 if !px.is_finite()||!py.is_finite()||px<0.||py<0.||px>=width as f32||py>=height as f32{return None}
 (py as usize).checked_mul(width as usize)?.checked_add(px as usize)
}
/// Caller must reject globally changed lighting, geometry or integrator revisions.
/// Neighborhood bounds must be computed from current-frame linear radiance.
pub fn resolve(now:History,old:Option<History>,expected_previous_depth:f32,lo:V,hi:V,p:Policy)->History{
 let Some(old)=old else{return now};
 if !compatible(now.surface,old.surface,expected_previous_depth,p)||now.samples==0||old.samples==0||!(0..3).all(|i|lo[i].is_finite()&&hi[i].is_finite()&&lo[i]<=hi[i]&&old.radiance[i].is_finite()&&now.radiance[i].is_finite()){return now}
 let count=old.samples.min(p.max_history);let total=u64::from(count)+u64::from(now.samples);
 let w=count as f32/total as f32;
 History{surface:now.surface,radiance:std::array::from_fn(|i|now.radiance[i]*(1.-w)+old.radiance[i].clamp(lo[i],hi[i])*w),samples:total.min(u64::from(u32::MAX)) as u32}
}
#[cfg(test)]
mod tests{
 use super::*;
 fn h()->History{History{surface:Surface{object:1,material:2,depth:2.,normal:[0.,1.,0.]},radiance:[1.;3],samples:4}}
 #[test]fn rejects_disocclusion(){let a=h();let mut b=a;b.surface.object=3;assert_eq!(resolve(a,Some(b),2.,[0.;3],[2.;3],Policy::default()).samples,4);b=a;b.surface.depth=3.;assert!(!compatible(a.surface,b.surface,2.,Policy::default()));}
 #[test]fn clamps_history(){let a=h();let mut b=a;b.radiance=[100.;3];let r=resolve(a,Some(b),2.,[0.;3],[2.;3],Policy::default());assert_eq!(r.radiance,[1.5;3]);assert_eq!(r.samples,8);}
 #[test]fn motion_bounds(){assert_eq!(reproject(2,3,[-1.,1.],8,8),Some(33));assert_eq!(reproject(0,0,[-1.,0.],8,8),None);assert_eq!(reproject(0,0,[f32::NAN,0.],8,8),None);}
}
