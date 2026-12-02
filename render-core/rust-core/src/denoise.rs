//! Linear radiance accumulation and portable feature-guided spatial filter.
use crate::scene::{V,dot};
#[derive(Clone,Copy,Default)]
pub struct Pixel{pub sum:V,pub count:u32,pub mean:f32,pub m2:f32}
#[derive(Clone,Copy,Default)]
pub struct Guide{pub normal:V,pub albedo:V,pub depth:f32,pub variance:f32}
pub fn atrous(input:&[V],guide:&[Guide],w:usize,h:usize,passes:usize)->Result<Vec<V>, &'static str>{
 atrous_ids(input,guide,None,w,h,passes)
}
pub fn atrous_ids(input:&[V],guide:&[Guide],ids:Option<&[Option<(u32,u32)>]>,w:usize,h:usize,passes:usize)->Result<Vec<V>,&'static str>{
 if ids.is_some_and(|v|v.len()!=input.len()){return Err("invalid identities")}
 if w.checked_mul(h)!=Some(input.len())||guide.len()!=input.len()||w==0||h==0||passes>5{return Err("invalid shape")}
 let mut a=input.to_vec();let mut b=a.clone();let kernel=[1.,4.,6.,4.,1.];
 for pass in 0..passes{let step=1isize<<pass;for y in 0..h{for x in 0..w{let i=y*w+x;let g=guide[i];let mut sum=[0.;3];let mut total=0.;
 for dy in -2isize..=2{for dx in -2isize..=2{let xx=x as isize+dx*step;let yy=y as isize+dy*step;if xx<0||yy<0||xx>=w as isize||yy>=h as isize{continue}let j=yy as usize*w+xx as usize;let q=guide[j];if ids.is_some_and(|v|v[i]!=v[j]){continue}
 let diff=|a:V,b:V| (0..3).map(|k|(a[k]-b[k]).powi(2)).sum::<f32>();
 let nw=if i==j{1.}else{dot(g.normal,q.normal).clamp(0.,1.).powi(32)};
 let weight=kernel[(dx+2) as usize]*kernel[(dy+2) as usize]*nw*(-diff(g.albedo,q.albedo)*32.-(g.depth-q.depth).abs()/(0.01+0.02*g.depth.abs())-diff(a[i],a[j])/(0.0001+4.*(g.variance+q.variance).max(0.))).exp();
 for k in 0..3{sum[k]+=a[j][k]*weight;}total+=weight;
 }}b[i]=if total>0.{sum.map(|v|v/total)}else{a[i]};
 }}std::mem::swap(&mut a,&mut b);}Ok(a)
}
#[cfg(test)]mod tests{use super::*;#[test]fn constant(){let a=vec![[0.4;3];16];let g=vec![Guide{normal:[0.,1.,0.],albedo:[0.5;3],depth:1.,variance:0.1};16];for p in atrous(&a,&g,4,4,3).unwrap(){assert!((p[0]-0.4).abs()<1e-6);}}}

#[cfg(test)]mod boundary_tests{use super::*;#[test]fn identity_boundary(){let g=vec![Guide{normal:[0.,1.,0.],albedo:[0.5;3],depth:1.,variance:100.};2];let a=vec![[0.;3],[1.;3]];assert_eq!(atrous_ids(&a,&g,Some(&[Some((1,0)),Some((2,0))]),2,1,3).unwrap(),a);}}
pub fn atrous_separable(input:&[V],guide:&[Guide],ids:Option<&[Option<(u32,u32)>]>,w:usize,h:usize,passes:usize)->Result<Vec<V>,&'static str>{
 if ids.is_some_and(|v|v.len()!=input.len()){return Err("invalid identities")}
 if w.checked_mul(h)!=Some(input.len())||guide.len()!=input.len()||w==0||h==0||passes>5{return Err("invalid shape")}
 let mut a=input.to_vec();let mut b=a.clone();let kernel=[1.,4.,6.,4.,1.];
 for pass in 0..passes{let step=1isize<<pass;for axis in 0..2{for y in 0..h{for x in 0..w{let i=y*w+x;let g=guide[i];let mut sum=[0.;3];let mut total=0.;
 for k in -2isize..=2{let (dx,dy)=if axis==0{(k,0)}else{(0,k)};let xx=x as isize+dx*step;let yy=y as isize+dy*step;if xx<0||yy<0||xx>=w as isize||yy>=h as isize{continue}let j=yy as usize*w+xx as usize;let q=guide[j];if ids.is_some_and(|v|v[i]!=v[j]){continue}
 let diff=|a:V,b:V| (0..3).map(|k|(a[k]-b[k]).powi(2)).sum::<f32>();
 let nw=if i==j{1.}else{dot(g.normal,q.normal).clamp(0.,1.).powi(32)};
 let weight=kernel[(k+2) as usize]*nw*(-diff(g.albedo,q.albedo)*32.-(g.depth-q.depth).abs()/(0.01+0.02*g.depth.abs())-diff(a[i],a[j])/(0.0001+4.*(g.variance+q.variance).max(0.))).exp();
 for k in 0..3{sum[k]+=a[j][k]*weight;}total+=weight;
 }b[i]=if total>0.{sum.map(|v|v/total)}else{a[i]};
 }}std::mem::swap(&mut a,&mut b);}}Ok(a)
}

#[cfg(test)]mod separable_tests{use super::*;#[test]fn constant_and_boundary(){let g=vec![Guide{normal:[0.,1.,0.],albedo:[0.5;3],depth:1.,variance:100.};16];let a:Vec<V>=(0..16).map(|i|if i%4<2{[0.25;3]}else{[1.;3]}).collect();let ids:Vec<_>=(0..16).map(|i|Some(((i%4/2)as u32,0))).collect();let b=atrous_separable(&a,&g,Some(&ids),4,4,3).unwrap();for (x,y) in a.iter().zip(b){assert!((x[0]-y[0]).abs()<1e-6);}}}
