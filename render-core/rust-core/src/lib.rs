//! Initial parity kernels ported from baseline/r05f16f.wgsl.
pub struct Rng(pub u32);
impl Rng {
    pub fn next_f32(&mut self) -> f32 {
        self.0=self.0.wrapping_mul(747796405).wrapping_add(2891336453);
        let w=((self.0 >> ((self.0 >> 28)+4)) ^ self.0).wrapping_mul(277803737);
        (((w >> 22)^w)>>8) as f32 / 16777216.0
    }
}
pub fn power(a:f32,b:f32)->f32 {a*a/(a*a+b*b).max(1e-20)}
pub fn light_pdf(dist:f32,ly:f32)->f32 {dist*dist/(0.49*ly.max(1e-6))}
pub fn ggx_d(nh:f32)->f32 {let a2=0.32_f32.powi(4);let d=nh*nh*(a2-1.0)+1.0;a2/(std::f32::consts::PI*d*d)}
pub fn smith(n:f32)->f32 {let a2=0.32_f32.powi(4);2.0*n/(n+(a2+(1.0-a2)*n*n).sqrt())}
pub fn white_override(c:[f32;3],material:u32,emission:f32,policy:u32)->([f32;3],u32){
    if policy>0 && emission==0.0 && (policy==1 || material!=3) {([0.75;3],0)} else {(c,material)}
}
#[cfg(test)]
mod tests {
 use super::*;
 #[test] fn rng_range(){let mut r=Rng(17);for _ in 0..10000 {let x=r.next_f32();assert!((0.0..1.0).contains(&x));}}
 #[test] fn mis_partition(){for i in 1..100 {let a=i as f32;assert!((power(a,3.0)+power(3.0,a)-1.0).abs()<1e-6);}}
 #[test] fn white_policy(){assert_eq!(white_override([0.2;3],3,0.0,2),([0.2;3],3));assert_eq!(white_override([0.2;3],3,0.0,1),([0.75;3],0));assert_eq!(white_override([0.2;3],0,12.0,1),([0.2;3],0));}
}

// Scalar ABI: no JS glue, pointers or shared memory required.
#[no_mangle] pub extern "C" fn prc_abi_version()->u32 {1}
#[no_mangle] pub extern "C" fn prc_rng(seed:u32)->f32 {Rng(seed).next_f32()}
#[no_mangle] pub extern "C" fn prc_mis(a:f32,b:f32)->f32 {power(a,b)}
#[no_mangle] pub extern "C" fn prc_ggx(n:f32)->f32 {ggx_d(n)}
#[no_mangle] pub extern "C" fn prc_smith(n:f32)->f32 {smith(n)}
#[no_mangle] pub extern "C" fn prc_white_material(m:u32,e:f32,p:u32)->u32 {white_override([0.2;3],m,e,p).1}

pub mod scene;

pub mod triangle;
pub mod bvh;

pub mod mesh_scene;

pub mod specimens;

pub mod optics;

pub mod denoise;

pub mod backend;

pub mod temporal;

pub mod gpu_scene;

pub mod scene_cache;

pub mod invalidation;

pub mod render_session;

pub mod world_changes;

pub mod persistent;

pub mod worker_pool;

pub mod world_adapter;

pub mod surface_map;

pub mod ledger_consumer;

pub mod viewport_controller;

pub mod viewport_camera;

pub mod viewport_display;

pub mod viewport_filter;

pub mod viewport_guides;

pub mod portal;

pub mod radiance_cache;

pub mod directional_radiance;
