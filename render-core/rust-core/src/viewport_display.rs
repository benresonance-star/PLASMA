//! Display-only transform of scene-linear AP1 radiance. No accumulation mutation.
use crate::scene::V;
fn dot(a:V,b:V)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn rgb(c:V)->V{[dot(c,[1.705051,-0.621792,-0.083259]),dot(c,[-0.130257,1.140805,-0.010548]),dot(c,[-0.024003,-0.128969,1.152972])]}
pub fn display_pixel(v:V,ev:f32)->[u8;3]{let exposure=ev.clamp(-8.,8.).exp2();rgb(v.map(|x|x*exposure)).map(|x|{let x=x.max(0.);let m=if x.is_infinite(){1.}else{x/(1.+x)};let s=if m<=0.0031308{12.92*m}else{1.055*m.powf(1./2.4)-0.055};(s*255.+0.5) as u8})}
pub fn rgba8(pixels:&[V],ev:f32)->Result<Vec<u8>,&'static str>{if !ev.is_finite()||pixels.iter().flatten().any(|x|!x.is_finite()){return Err("nonfinite display input")}let mut out=Vec::with_capacity(pixels.len().checked_mul(4).ok_or("image too large")?);for &v in pixels{out.extend(display_pixel(v,ev));out.push(255);}Ok(out)}
#[cfg(test)]mod tests{use super::*;#[test]fn exposure_only(){let v=vec![[0.2;3],[0.;3],[10.;3]];let old=v.clone();let a=rgba8(&v,0.).unwrap();let b=rgba8(&v,2.).unwrap();assert!(b[0]>a[0]);assert_eq!(a[3],255);assert_eq!(&a[4..8],&[0,0,0,255]);assert_eq!(v,old);assert!(rgba8(&v,f32::NAN).is_err());}}
