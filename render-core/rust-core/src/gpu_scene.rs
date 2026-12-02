//! Explicit little-endian storage-buffer ABI v1. No unsafe casts.
use crate::triangle::Triangle;
pub const TRIANGLE_STRIDE:usize=64;
pub const NODE_STRIDE:usize=48;
pub const MATERIAL_STRIDE:usize=32;
pub const LIGHT_STRIDE:usize=32;
#[derive(Clone,Copy,Debug)]
pub struct Node {pub min:[f32;3],pub max:[f32;3],pub left:u32,pub right:u32,pub first:u32,pub count:u32}
#[derive(Clone,Copy,Debug)]
pub struct Material {pub base:[f32;3],pub roughness:f32,pub emission:[f32;3],pub flags:u32}
#[derive(Clone,Copy,Debug)]
pub struct Light {pub center:[f32;3],pub half_x:f32,pub radiance:[f32;3],pub half_z:f32}
fn f(out:&mut Vec<u8>,x:f32){out.extend(x.to_le_bytes())}
fn u(out:&mut Vec<u8>,x:u32){out.extend(x.to_le_bytes())}
fn v(out:&mut Vec<u8>,x:[f32;3]){for a in x{f(out,a)}}
pub fn triangles(items:&[Triangle])->Vec<u8>{let mut out=Vec::new();for t in items{for p in t.vertices{v(&mut out,p);f(&mut out,0.)}u(&mut out,t.material);u(&mut out,t.object);u(&mut out,0);u(&mut out,0);}out}
pub fn nodes(items:&[Node])->Vec<u8>{let mut out=Vec::new();for n in items{v(&mut out,n.min);f(&mut out,0.);v(&mut out,n.max);f(&mut out,0.);for x in [n.left,n.right,n.first,n.count]{u(&mut out,x)}}out}
pub fn materials(items:&[Material])->Vec<u8>{let mut out=Vec::new();for m in items{v(&mut out,m.base);f(&mut out,m.roughness);v(&mut out,m.emission);u(&mut out,m.flags)}out}
pub fn lights(items:&[Light])->Vec<u8>{let mut out=Vec::new();for l in items{v(&mut out,l.center);f(&mut out,l.half_x);v(&mut out,l.radiance);f(&mut out,l.half_z)}out}
#[cfg(test)]
mod tests{use super::*;#[test]fn abi(){let t=Triangle{vertices:[[1.,2.,3.];3],material:7,object:42};let b=triangles(&[t]);assert_eq!(b.len(),TRIANGLE_STRIDE);assert_eq!(&b[48..52],&7u32.to_le_bytes());assert_eq!(&b[52..56],&42u32.to_le_bytes());assert_eq!(nodes(&[Node{min:[0.;3],max:[1.;3],left:0,right:0,first:0,count:1}]).len(),NODE_STRIDE);assert_eq!(materials(&[Material{base:[1.;3],roughness:0.5,emission:[0.;3],flags:0}]).len(),MATERIAL_STRIDE);assert_eq!(lights(&[Light{center:[0.;3],half_x:1.,radiance:[1.;3],half_z:1.}]).len(),LIGHT_STRIDE);}}
