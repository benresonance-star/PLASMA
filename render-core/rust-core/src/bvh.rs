use crate::{scene::V,triangle::{Triangle,TriangleHit}};
#[derive(Clone,Copy)]
struct Bounds{lo:V,hi:V}
impl Bounds{
 fn of(t:&Triangle)->Self{let(lo,hi)=t.bounds();Self{lo,hi}}
 fn union(self,b:Self)->Self{Self{lo:std::array::from_fn(|i|self.lo[i].min(b.lo[i])),hi:std::array::from_fn(|i|self.hi[i].max(b.hi[i]))}}
 fn area(self)->f32{let d:V=std::array::from_fn(|i|(self.hi[i]-self.lo[i]).max(0.));2.*(d[0]*d[1]+d[1]*d[2]+d[2]*d[0])}
 fn hit(self,o:V,d:V,mut near:f32,mut far:f32)->bool{
 for i in 0..3{if d[i]==0.{if o[i]<self.lo[i]||o[i]>self.hi[i]{return false}}else{let a=(self.lo[i]-o[i])/d[i];let b=(self.hi[i]-o[i])/d[i];near=near.max(a.min(b));far=far.min(a.max(b));if far<near{return false}}}true
 }
}
enum Node{Leaf(Bounds,Vec<usize>),Branch(Bounds,Box<Node>,Box<Node>)}
impl Node{
 fn build(bounds:&[Bounds],centers:&[V],mut ids:Vec<usize>)->Self{
 let b=ids.iter().map(|&i|bounds[i]).reduce(Bounds::union).unwrap();
 if ids.len()<=4{return Self::Leaf(b,ids)}
 let mut best=(f32::INFINITY,ids.clone(),ids.len()/2);
 for axis in 0..3{
 let mut order=ids.clone();order.sort_by(|&a,&c|{centers[a][axis].total_cmp(&centers[c][axis]).then(a.cmp(&c))});
 let n=order.len();let mut prefix=vec![bounds[order[0]];n];let mut suffix=vec![bounds[order[n-1]];n];
 for i in 1..n{prefix[i]=prefix[i-1].union(bounds[order[i]]);}
 for i in (0..n-1).rev(){suffix[i]=suffix[i+1].union(bounds[order[i]]);}
 let mut axis_cost=best.0;let mut axis_split=None;
 for i in 1..n{let cost=prefix[i-1].area()*i as f32+suffix[i].area()*(n-i) as f32;if cost<axis_cost{axis_cost=cost;axis_split=Some(i);}}
 if let Some(i)=axis_split{best=(axis_cost,order,i);}
 }
 ids=best.1;let right=ids.split_off(best.2);
 Self::Branch(b,Box::new(Self::build(bounds,centers,ids)),Box::new(Self::build(bounds,centers,right)))
 }
 fn blocked(&self,ts:&[Triangle],o:V,d:V,min:f32,max:f32)->bool{match self{Self::Leaf(b,ids)=>b.hit(o,d,min,max)&&ids.iter().any(|&i|ts[i].intersect(o,d,min,max).is_some()),Self::Branch(b,l,r)=>b.hit(o,d,min,max)&&(l.blocked(ts,o,d,min,max)||r.blocked(ts,o,d,min,max))}}
 fn query(&self,ts:&[Triangle],o:V,d:V,min:f32,max:f32,best:&mut Option<(usize,TriangleHit)>){
 let limit=best.as_ref().map_or(max,|(_,h)|h.t);
 match self{
 Self::Leaf(b,ids)=>{if !b.hit(o,d,min,limit){return}for &i in ids{let limit=best.as_ref().map_or(max,|(_,h)|h.t);if let Some(h)=ts[i].intersect(o,d,min,limit){if best.as_ref().map_or(true,|(j,k)|h.t<k.t||(h.t==k.t&&i<*j)){*best=Some((i,h));}}}},
 Self::Branch(b,l,r)=>{if b.hit(o,d,min,limit){l.query(ts,o,d,min,max,best);r.query(ts,o,d,min,max,best);}}
 }
 }
}
pub struct Bvh{triangles:Vec<Triangle>,root:Option<Node>}
impl Bvh{
 pub fn new(triangles:Vec<Triangle>)->Result<Self,&'static str>{
 if triangles.iter().any(|t|t.vertices.iter().flatten().any(|v|!v.is_finite())){return Err("nonfinite geometry")}
 let root=if triangles.is_empty(){None}else{{let bounds:Vec<_>=triangles.iter().map(Bounds::of).collect();let centers:Vec<V>=triangles.iter().map(|t|std::array::from_fn(|axis|t.vertices.iter().map(|v|v[axis]).sum::<f32>())).collect();Some(Node::build(&bounds,&centers,(0..triangles.len()).collect()))}};Ok(Self{triangles,root})
 }
 pub fn occluded(&self,o:V,d:V,min:f32,max:f32)->bool{self.root.as_ref().is_some_and(|r|r.blocked(&self.triangles,o,d,min,max))}
 pub fn intersect(&self,o:V,d:V,min:f32,max:f32)->Option<TriangleHit>{let mut best=None;if let Some(root)=&self.root{root.query(&self.triangles,o,d,min,max,&mut best)}best.map(|(_,h)|h)}
}
#[cfg(test)]mod tests{
 use super::*;use crate::Rng;
 #[test]fn parity(){let mut r=Rng(42);let ts:Vec<_>=(0..256).map(|i|{let x=r.next_f32()*4.;let y=r.next_f32()*4.;let z=r.next_f32()*4.;Triangle{vertices:[[x,y,z],[x+0.3,y,z],[x,y+0.3,z]],material:0,object:i}}).collect();let b=Bvh::new(ts.clone()).unwrap();for _ in 0..4096{let o=[r.next_f32()*4.,r.next_f32()*4.,5.];let d=[0.,0.,-1.];let brute=ts.iter().filter_map(|t|t.intersect(o,d,0.001,100.)).min_by(|a,b|a.t.total_cmp(&b.t).then(a.object.cmp(&b.object)));let h=b.intersect(o,d,0.001,100.);assert_eq!(b.occluded(o,d,0.001,100.),brute.is_some());assert_eq!(h.map(|h|(h.t,h.object)),brute.map(|h|(h.t,h.object)));}}
 #[test]fn empty(){assert!(Bvh::new(vec![]).unwrap().intersect([0.;3],[0.,0.,1.],0.001,100.).is_none());}
}
