use std::sync::Arc;
use crate::{scene::V,triangle::{Triangle,TriangleHit}};
const PAGE:usize=256;
#[derive(Clone)]
pub struct TrianglePages{pages:Vec<Arc<Vec<Triangle>>>,len:usize}
impl TrianglePages{
 fn new(ts:Vec<Triangle>)->Self{let len=ts.len();let mut pages=Vec::new();let mut it=ts.into_iter();loop{let page:Vec<_>=it.by_ref().take(PAGE).collect();if page.is_empty(){break}pages.push(Arc::new(page));}Self{pages,len}}
 pub fn len(&self)->usize{self.len}
 pub fn is_empty(&self)->bool{self.len==0}
 pub fn iter(&self)->impl Iterator<Item=&Triangle>{self.pages.iter().flat_map(|p|p.iter())}
 pub fn to_vec(&self)->Vec<Triangle>{self.iter().cloned().collect()}
}
impl std::ops::Index<usize> for TrianglePages{type Output=Triangle;fn index(&self,i:usize)->&Triangle{&self.pages[i/PAGE][i%PAGE]}}
impl std::ops::IndexMut<usize> for TrianglePages{fn index_mut(&mut self,i:usize)->&mut Triangle{&mut Arc::make_mut(&mut self.pages[i/PAGE])[i%PAGE]}}
#[derive(Clone,Copy)]
struct Bounds{lo:V,hi:V}
impl Bounds{
 fn of(t:&Triangle)->Self{let(lo,hi)=t.bounds();Self{lo,hi}}
 fn union(self,b:Self)->Self{Self{lo:std::array::from_fn(|i|self.lo[i].min(b.lo[i])),hi:std::array::from_fn(|i|self.hi[i].max(b.hi[i]))}}
 fn area(self)->f32{let d:V=std::array::from_fn(|i|(self.hi[i]-self.lo[i]).max(0.));2.*(d[0]*d[1]+d[1]*d[2]+d[2]*d[0])}
 fn hit(self,o:V,d:V,near:f32,far:f32)->bool{self.entry(o,d,near,far).is_some()}
 fn entry(self,o:V,d:V,mut near:f32,mut far:f32)->Option<f32>{
 for i in 0..3{if d[i]==0.{if o[i]<self.lo[i]||o[i]>self.hi[i]{return None}}else{let a=(self.lo[i]-o[i])/d[i];let b=(self.hi[i]-o[i])/d[i];let lo=a.min(b);let hi=a.max(b); // Conservative slab interval; triangle intersection remains authoritative.
 let pad=8.*f32::EPSILON;let lo=if lo.is_finite(){lo-lo.abs()*pad-f32::MIN_POSITIVE}else{lo};let hi=if hi.is_finite(){hi+hi.abs()*pad+f32::MIN_POSITIVE}else{hi};near=near.max(lo);far=far.min(hi);if far<near{return None}}}Some(near)
 }
}
#[derive(Clone)]
enum Node{Leaf(Bounds,Vec<usize>),Branch(Bounds,Arc<Node>,Arc<Node>)}
impl Node{
 fn refit(&mut self,ts:&TrianglePages)->Bounds{
 match self{
 Self::Leaf(b,ids)=>{*b=ids.iter().map(|&i|Bounds::of(&ts[i])).reduce(Bounds::union).unwrap();*b},
 Self::Branch(b,l,r)=>{*b=Arc::make_mut(l).refit(ts).union(Arc::make_mut(r).refit(ts));*b}
 }}
 fn refit_dirty(&mut self,ts:&TrianglePages,dirty:&[bool],stats:&mut RefitStats)->bool{
 match self{
 Self::Leaf(b,ids)=>{if !ids.iter().any(|&i|dirty[i]){return false} *b=ids.iter().map(|&i|Bounds::of(&ts[i])).reduce(Bounds::union).unwrap();stats.leaves+=1;true},
 Self::Branch(b,l,r)=>{let a=Arc::make_mut(l).refit_dirty(ts,dirty,stats);let c=Arc::make_mut(r).refit_dirty(ts,dirty,stats);if a||c{*b=l.bounds().union(r.bounds());stats.branches+=1;true}else{false}}
 }}
 fn index_paths(&self,path:&mut Vec<bool>,paths:&mut [Vec<bool>]){
 match self{Self::Leaf(_,ids)=>{for &i in ids{paths[i]=path.clone();}},Self::Branch(_,l,r)=>{path.push(false);l.index_paths(path,paths);path.pop();path.push(true);r.index_paths(path,paths);path.pop();}}
 }
 fn refit_path(&mut self,ts:&TrianglePages,path:&[bool],stats:&mut RefitStats){
 match self{Self::Leaf(b,ids)=>{debug_assert!(path.is_empty());*b=ids.iter().map(|&i|Bounds::of(&ts[i])).reduce(Bounds::union).unwrap();stats.leaves+=1;},Self::Branch(b,l,r)=>{if path[0]{Arc::make_mut(r).refit_path(ts,&path[1..],stats)}else{Arc::make_mut(l).refit_path(ts,&path[1..],stats)}*b=l.bounds().union(r.bounds());stats.branches+=1;}}
 }
 fn quality_cost(&self)->f64{
 match self{Self::Leaf(b,ids)=>b.area() as f64*ids.len() as f64,Self::Branch(b,l,r)=>b.area() as f64+l.quality_cost()+r.quality_cost()}
 }
 fn bounds(&self)->Bounds{match self{Self::Leaf(b,_)|Self::Branch(b,_,_)=>*b}}

 fn build(bounds:&[Bounds],centers:&[V],mut ids:Vec<usize>,binned:bool)->Self{
 let b=ids.iter().map(|&i|bounds[i]).reduce(Bounds::union).unwrap();
 if ids.len()<=4{return Self::Leaf(b,ids)}
 if binned{
 const N:usize=16;
 let mut best=(f32::INFINITY,0usize,0usize,0f32,0f32);
 for axis in 0..3{
 let lo=ids.iter().map(|&i|centers[i][axis]).fold(f32::INFINITY,f32::min);
 let hi=ids.iter().map(|&i|centers[i][axis]).fold(f32::NEG_INFINITY,f32::max);
 let span=hi-lo;if !span.is_finite()||span<=0.{continue}
 let bin=|i:usize|(((centers[i][axis]-lo)/span*N as f32) as usize).min(N-1);
 let mut bins=[None::<Bounds>;N];let mut counts=[0usize;N];
 for &i in &ids{let k=bin(i);counts[k]+=1;bins[k]=Some(bins[k].map_or(bounds[i],|b|b.union(bounds[i])));}
 for k in 1..N{
 let a=counts[..k].iter().sum::<usize>();let c=ids.len()-a;if a==0||c==0{continue}
 let l=bins[..k].iter().flatten().copied().reduce(Bounds::union).unwrap();
 let r=bins[k..].iter().flatten().copied().reduce(Bounds::union).unwrap();
 let cost=l.area()*a as f32+r.area()*c as f32;
 if cost<best.0{best=(cost,axis,k,lo,span);}
 }}
 let split=if best.0.is_finite(){let (_,axis,k,lo,span)=best;let bin=|i:usize|(((centers[i][axis]-lo)/span*N as f32) as usize).min(N-1);let (left,right):(Vec<_>,Vec<_>)=ids.iter().copied().partition(|&i|bin(i)<k);if left.is_empty()||right.is_empty(){None}else{Some((left,right))}}else{None};
 let (left,right)=split.unwrap_or_else(||{let right=ids.split_off(ids.len()/2);(ids,right)});
 return Self::Branch(b,Arc::new(Self::build(bounds,centers,left,true)),Arc::new(Self::build(bounds,centers,right,true)));
 }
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
 Self::Branch(b,Arc::new(Self::build(bounds,centers,ids,false)),Arc::new(Self::build(bounds,centers,right,false)))
 }
 fn blocked(&self,ts:&TrianglePages,o:V,d:V,min:f32,max:f32)->bool{match self{Self::Leaf(b,ids)=>b.hit(o,d,min,max)&&ids.iter().any(|&i|ts[i].intersect(o,d,min,max).is_some()),Self::Branch(b,l,r)=>b.hit(o,d,min,max)&&(l.blocked(ts,o,d,min,max)||r.blocked(ts,o,d,min,max))}}
 fn query(&self,ts:&TrianglePages,o:V,d:V,min:f32,max:f32,best:&mut Option<(usize,TriangleHit)>){
 let limit=best.as_ref().map_or(max,|(_,h)|h.t);
 match self{
 Self::Leaf(b,ids)=>{if !b.hit(o,d,min,limit){return}for &i in ids{let limit=best.as_ref().map_or(max,|(_,h)|h.t);if let Some(h)=ts[i].intersect(o,d,min,limit){if best.as_ref().map_or(true,|(j,k)|h.t<k.t||(h.t==k.t&&i<*j)){*best=Some((i,h));}}}},
 Self::Branch(b,l,r)=>{if b.hit(o,d,min,limit){
 let a=l.bounds().entry(o,d,min,limit);let c=r.bounds().entry(o,d,min,limit);
 match (a,c){
 (Some(x),Some(y))=>{let(first,second,entry)=if x<=y{(l,r,y)}else{(r,l,x)};first.query(ts,o,d,min,max,best);if entry<=best.as_ref().map_or(max,|(_,h)|h.t){second.query(ts,o,d,min,max,best);}},
 (Some(_),None)=>l.query(ts,o,d,min,max,best),
 (None,Some(_))=>r.query(ts,o,d,min,max,best),
 _=>{}
 }
 }}
 }
 }
}

// Experimental contiguous traversal representation. Built from the same tree,
// preserving leaf order and conservative intersection semantics.
#[derive(Clone,Copy)]
struct FlatNode{bounds:Bounds,left:usize,right:usize,ids:[usize;4],count:usize}
#[derive(Clone)]
pub struct FlatTraversal{nodes:Vec<Arc<Vec<FlatNode>>>,len:usize,triangles:TrianglePages,paths:Arc<Vec<Vec<bool>>>}
impl FlatTraversal{
 fn node(&self,i:usize)->&FlatNode{&self.nodes[i/PAGE][i%PAGE]}
 fn node_mut(&mut self,i:usize)->&mut FlatNode{&mut Arc::make_mut(&mut self.nodes[i/PAGE])[i%PAGE]}
 fn append(&mut self,n:&Node)->usize{
 let i=self.len;if i%PAGE==0{self.nodes.push(Arc::new(Vec::with_capacity(PAGE)));}Arc::make_mut(self.nodes.last_mut().unwrap()).push(FlatNode{bounds:n.bounds(),left:0,right:0,ids:[0;4],count:0});self.len+=1;
 match n{Node::Leaf(_,ids)=>{self.node_mut(i).count=ids.len();self.node_mut(i).ids[..ids.len()].copy_from_slice(ids);},Node::Branch(_,l,r)=>{let a=self.append(l);let b=self.append(r);self.node_mut(i).left=a;self.node_mut(i).right=b;}}
 i
 }
 /// Update this independent experimental snapshot; topology must remain unchanged.
 pub fn refit_sparse(&mut self,edits:&[(usize,[V;3])])->Result<(),&'static str>{
 let mut seen=std::collections::BTreeSet::new();for (i,v) in edits{if *i>=self.triangles.len()||!seen.insert(*i)||v.iter().flatten().any(|x|!x.is_finite()){return Err("invalid sparse edit")}}
 for (i,v) in edits{self.triangles[*i].vertices=*v;let path=self.paths[*i].clone();let mut nodes=vec![0];for right in path{let n=self.node(*nodes.last().unwrap());nodes.push(if right{n.right}else{n.left});}
 for j in nodes.into_iter().rev(){let n=*self.node(j);let b=if n.count>0{n.ids[..n.count].iter().map(|&k|Bounds::of(&self.triangles[k])).reduce(Bounds::union).unwrap()}else{self.node(n.left).bounds.union(self.node(n.right).bounds)};self.node_mut(j).bounds=b;}
 }Ok(())
 }
 fn blocked(&self,i:usize,ts:&TrianglePages,o:V,d:V,min:f32,max:f32)->bool{
 let n=self.node(i);if !n.bounds.hit(o,d,min,max){return false}
 if n.count>0{return n.ids[..n.count].iter().any(|&j|ts[j].intersect(o,d,min,max).is_some())}
 self.blocked(n.left,ts,o,d,min,max)||self.blocked(n.right,ts,o,d,min,max)
 }
 fn query(&self,i:usize,o:V,d:V,min:f32,max:f32,best:&mut Option<(usize,TriangleHit)>){
 let n=self.node(i);let limit=best.as_ref().map_or(max,|(_,h)|h.t);if !n.bounds.hit(o,d,min,limit){return}
 if n.count>0{for &j in &n.ids[..n.count]{if let Some(h)=self.triangles[j].intersect(o,d,min,best.as_ref().map_or(max,|(_,h)|h.t)){if best.as_ref().map_or(true,|(k,v)|h.t<v.t||(h.t==v.t&&j<*k)){*best=Some((j,h));}}}return}
 let a=self.node(n.left).bounds.entry(o,d,min,limit);let b=self.node(n.right).bounds.entry(o,d,min,limit);
 match(a,b){(Some(x),Some(y))=>{let (first,second,entry)=if x<=y{(n.left,n.right,y)}else{(n.right,n.left,x)};self.query(first,o,d,min,max,best);if entry<=best.as_ref().map_or(max,|(_,h)|h.t){self.query(second,o,d,min,max,best)}},(Some(_),None)=>self.query(n.left,o,d,min,max,best),(None,Some(_))=>self.query(n.right,o,d,min,max,best),_=>{}}
 }
 pub fn intersect(&self,o:V,d:V,min:f32,max:f32)->Option<TriangleHit>{let mut best=None;if !self.nodes.is_empty(){self.query(0,o,d,min,max,&mut best)}best.map(|(_,h)|h)}
 pub fn occluded(&self,o:V,d:V,min:f32,max:f32)->bool{!self.nodes.is_empty()&&self.blocked(0,&self.triangles,o,d,min,max)}
}

#[derive(Default,Debug,PartialEq,Eq)]
pub struct RefitStats{pub triangles:usize,pub leaves:usize,pub branches:usize}
#[derive(Debug,Clone,Copy)]
pub struct BvhQuality{pub baseline:f64,pub current:f64,pub ratio:Option<f64>,pub rebuild_recommended:bool}
#[derive(Clone)]
pub struct Bvh{triangles:TrianglePages,root:Option<Node>,paths:Arc<Vec<Vec<bool>>>,objects:Arc<std::collections::BTreeMap<u32,Vec<usize>>>,baseline_cost:f64}
impl Bvh{
 pub fn flat_snapshot(&self)->FlatTraversal{let mut f=FlatTraversal{nodes:Vec::new(),len:0,triangles:self.triangles.clone(),paths:self.paths.clone()};if let Some(r)=&self.root{f.append(r);}f}
 pub fn new(triangles:Vec<Triangle>)->Result<Self,&'static str>{Self::with_binned(triangles,std::env::var_os("PRC_BINNED_BVH").is_some())}
 pub fn with_binned(triangles:Vec<Triangle>,binned:bool)->Result<Self,&'static str>{
 if triangles.iter().any(|t|t.vertices.iter().flatten().any(|v|!v.is_finite())){return Err("nonfinite geometry")}
 let root=if triangles.is_empty(){None}else{{let bounds:Vec<_>=triangles.iter().map(Bounds::of).collect();let centers:Vec<V>=triangles.iter().map(|t|std::array::from_fn(|axis|t.vertices.iter().map(|v|v[axis]).sum::<f32>())).collect();Some(Node::build(&bounds,&centers,(0..triangles.len()).collect(),binned))}};let mut paths=vec![Vec::new();triangles.len()];if let Some(r)=&root{r.index_paths(&mut Vec::new(),&mut paths);}let mut objects=std::collections::BTreeMap::<u32,Vec<usize>>::new();for (i,t) in triangles.iter().enumerate(){objects.entry(t.object).or_default().push(i);}let baseline_cost=root.as_ref().map_or(0.,Node::quality_cost);Ok(Self{triangles:TrianglePages::new(triangles),root,paths:Arc::new(paths),objects:Arc::new(objects),baseline_cost})
 }
 /// Refit unchanged triangle topology; caller must preserve triangle index identity.
 pub fn refit(&mut self,triangles:Vec<Triangle>)->Result<(),&'static str>{
 if triangles.len()!=self.triangles.len(){return Err("triangle count changed")}
 if triangles.iter().any(|t|t.vertices.iter().flatten().any(|v|!v.is_finite())){return Err("nonfinite geometry")}
 if triangles.iter().zip(self.triangles.iter()).any(|(a,b)|a.object!=b.object){return Err("object identity changed")}
 self.refit_validated(triangles);Ok(())
 }
 /// Apply indexed vertex edits atomically after validating the entire change set.
 /// Explicit diagnostic; not called on the interactive edit path.
 pub fn quality(&self,threshold:f64)->Result<BvhQuality,&'static str>{
 if !threshold.is_finite()||threshold<=1.{return Err("invalid quality threshold")}
 let current=self.root.as_ref().map_or(0.,Node::quality_cost);
 let baseline=self.baseline_cost;
 let ratio=if baseline>0.&&baseline.is_finite()&&current.is_finite(){Some(current/baseline)}else{None};
 Ok(BvhQuality{baseline,current,ratio,rebuild_recommended:ratio.map_or(current>baseline||!current.is_finite(),|r|r>threshold)})
 }
 pub fn triangles(&self)->&TrianglePages{&self.triangles}
 pub fn object_triangles(&self,object:u32)->Option<&[usize]>{self.objects.get(&object).map(Vec::as_slice)}
 /// Translation of an existing renderer object; topology and identities remain unchanged.
 pub fn translate_object(&mut self,object:u32,delta:V)->Result<RefitStats,&'static str>{
 if delta.iter().any(|x|!x.is_finite()){return Err("nonfinite translation")}
 let ids=self.objects.get(&object).ok_or("unknown object")?;
 let edits:Vec<_>=ids.iter().map(|&i|(i,self.triangles[i].vertices.map(|v|std::array::from_fn(|k|v[k]+delta[k])))).collect();
 self.refit_sparse(&edits)
 }
 pub fn refit_sparse(&mut self,edits:&[(usize,[V;3])])->Result<RefitStats,&'static str>{
 let mut seen=std::collections::BTreeSet::new();
 for (i,v) in edits{if *i>=self.triangles.len()||!seen.insert(*i)||v.iter().flatten().any(|x|!x.is_finite()){return Err("invalid sparse edit")}}
 let mut paths=std::collections::BTreeSet::new();let mut stats=RefitStats::default();
 for (i,v) in edits{if self.triangles[*i].vertices!=*v{self.triangles[*i].vertices=*v;paths.insert(self.paths[*i].clone());stats.triangles+=1;}}
 if let Some(root)=&mut self.root{for path in paths{root.refit_path(&self.triangles,&path,&mut stats);}}
 Ok(stats)
 }
 fn refit_validated(&mut self,triangles:Vec<Triangle>)->RefitStats{
 let dirty:Vec<bool>=triangles.iter().zip(self.triangles.iter()).map(|(a,b)|a.vertices!=b.vertices).collect();
 let mut stats=RefitStats{triangles:dirty.iter().filter(|&&x|x).count(),..Default::default()};
 let triangles=TrianglePages::new(triangles);if stats.triangles>0{if let Some(root)=&mut self.root{root.refit_dirty(&triangles,&dirty,&mut stats);}}
 self.triangles=triangles;stats
 }
 pub fn occluded(&self,o:V,d:V,min:f32,max:f32)->bool{self.root.as_ref().is_some_and(|r|r.blocked(&self.triangles,o,d,min,max))}
 pub fn intersect(&self,o:V,d:V,min:f32,max:f32)->Option<TriangleHit>{let mut best=None;if let Some(root)=&self.root{root.query(&self.triangles,o,d,min,max,&mut best)}best.map(|(_,h)|h)}
}
#[cfg(test)]mod tests{
 use super::*;use crate::Rng;
 #[test]fn parity(){let mut r=Rng(42);let ts:Vec<_>=(0..256).map(|i|{let x=r.next_f32()*4.;let y=r.next_f32()*4.;let z=r.next_f32()*4.;Triangle{vertices:[[x,y,z],[x+0.3,y,z],[x,y+0.3,z]],material:0,object:i}}).collect();let b=Bvh::with_binned(ts.clone(),false).unwrap();let fast=Bvh::with_binned(ts.clone(),true).unwrap();for _ in 0..4096{let o=[r.next_f32()*4.,r.next_f32()*4.,5.];let d=[0.,0.,-1.];let brute=ts.iter().filter_map(|t|t.intersect(o,d,0.001,100.)).min_by(|a,b|a.t.total_cmp(&b.t).then(a.object.cmp(&b.object)));let h=b.intersect(o,d,0.001,100.);assert_eq!(fast.occluded(o,d,0.001,100.),brute.is_some());assert_eq!(fast.intersect(o,d,0.001,100.).map(|h|(h.t,h.object)),brute.as_ref().map(|h|(h.t,h.object)));assert_eq!(b.occluded(o,d,0.001,100.),brute.is_some());assert_eq!(h.map(|h|(h.t,h.object)),brute.map(|h|(h.t,h.object)));}}
 #[test]fn refit_moved_triangle(){
 let t=Triangle{vertices:[[0.,0.,0.],[1.,0.,0.],[0.,1.,0.]],material:0,object:1};
 let mut b=Bvh::with_binned(vec![t.clone()],true).unwrap();
 let mut moved=t.clone();for v in &mut moved.vertices{v[0]+=5.;}
 b.refit(vec![moved]).unwrap();
 assert!(!b.occluded([0.2,0.2,1.],[0.,0.,-1.],0.001,10.));
 assert!(b.occluded([5.2,0.2,1.],[0.,0.,-1.],0.001,10.));
 assert!(b.refit(vec![]).is_err());
 assert!(b.occluded([5.2,0.2,1.],[0.,0.,-1.],0.001,10.));
 }
 #[test]fn conservative_slab_boundary(){let b=Bounds{lo:[0.,0.,1.],hi:[1.,1.,1.]};let t=1f32;assert!(b.hit([0.5,0.5,0.],[0.,0.,1.],0.001,f32::from_bits(t.to_bits()-1)));assert!(!b.hit([0.5,0.5,0.],[0.,0.,1.],0.001,0.9));}
 #[test]fn dirty_refit_counts(){
 let ts:Vec<_>=(0..128).map(|i|Triangle{vertices:[[i as f32*3.,0.,0.],[i as f32*3.+1.,0.,0.],[i as f32*3.,1.,0.]],material:0,object:i}).collect();
 let mut b=Bvh::with_binned(ts.clone(),false).unwrap();
 assert_eq!(b.refit_validated(ts.clone()),RefitStats::default());
 let mut edited=ts.clone();for v in &mut edited[17].vertices{v[2]+=2.;}
 let stats=b.refit_validated(edited.clone());assert_eq!(stats.triangles,1);assert_eq!(stats.leaves,1);assert!(stats.branches>0);
 let fresh=Bvh::with_binned(edited,false).unwrap();
 for i in 0..128{let o=[i as f32*3.+0.2,0.2,4.];let d=[0.,0.,-1.];assert_eq!(b.intersect(o,d,0.001,10.).map(|h|(h.t,h.object)),fresh.intersect(o,d,0.001,10.).map(|h|(h.t,h.object)));}
 }
 #[test]fn sparse_transaction(){
 let ts:Vec<_>=(0..128).map(|i|Triangle{vertices:[[i as f32*3.,0.,0.],[i as f32*3.+1.,0.,0.],[i as f32*3.,1.,0.]],material:0,object:i}).collect();
 for mode in [false,true]{let mut b=Bvh::with_binned(ts.clone(),mode).unwrap();let mut edited=ts.clone();for v in &mut edited[17].vertices{v[2]+=2.;}
 assert!(b.refit_sparse(&[(17,edited[17].vertices),(128,edited[17].vertices)]).is_err());
 assert_eq!(b.intersect([51.2,0.2,4.],[0.,0.,-1.],0.001,10.).unwrap().t,4.);
 let stats=b.refit_sparse(&[(17,edited[17].vertices)]).unwrap();assert_eq!(stats.triangles,1);assert_eq!(stats.leaves,1);
 let fresh=Bvh::with_binned(edited,mode).unwrap();for i in 0..128{let o=[i as f32*3.+0.2,0.2,4.];let d=[0.,0.,-1.];assert_eq!(b.intersect(o,d,0.001,10.).map(|h|(h.t,h.object)),fresh.intersect(o,d,0.001,10.).map(|h|(h.t,h.object)));}
 assert_eq!(b.refit_sparse(&[(17,ts[17].vertices)]).unwrap().triangles,1);}
 }
 #[test]fn semantic_object_translation(){
 let a=Triangle{vertices:[[0.,0.,0.],[1.,0.,0.],[0.,1.,0.]],material:0,object:42};
 let b=Triangle{vertices:[[1.,1.,0.],[0.,1.,0.],[1.,0.,0.]],material:0,object:42};
 let c=Triangle{vertices:[[3.,0.,0.],[4.,0.,0.],[3.,1.,0.]],material:0,object:43};
 let mut tree=Bvh::with_binned(vec![a,b,c],false).unwrap();
 assert_eq!(tree.object_triangles(42),Some(&[0usize,1][..]));
 assert!(tree.translate_object(99,[1.,0.,0.]).is_err());
 assert!(tree.translate_object(42,[f32::NAN,0.,0.]).is_err());
 assert_eq!(tree.translate_object(42,[0.,0.,2.]).unwrap().triangles,2);
 let ray=[0.,0.,-1.];assert_eq!(tree.intersect([0.2,0.2,4.],ray,0.001,10.).unwrap().t,2.);
 assert_eq!(tree.intersect([3.2,0.2,4.],ray,0.001,10.).unwrap().t,4.);
 tree.translate_object(42,[0.,0.,-2.]).unwrap();
 assert_eq!(tree.intersect([0.2,0.2,4.],ray,0.001,10.).unwrap().t,4.);
 }
 #[test]fn quality_degradation(){
 let ts:Vec<_>=(0..128).map(|i|Triangle{vertices:[[i as f32*3.,0.,0.],[i as f32*3.+1.,0.,0.],[i as f32*3.,1.,0.]],material:0,object:i}).collect();
 let mut b=Bvh::with_binned(ts,false).unwrap();assert_eq!(b.quality(1.5).unwrap().ratio,Some(1.));
 b.translate_object(17,[10000.,0.,0.]).unwrap();assert!(b.quality(1.5).unwrap().rebuild_recommended);
 b.translate_object(17,[-10000.,0.,0.]).unwrap();assert_eq!(b.quality(1.5).unwrap().ratio,Some(1.));
 assert!(b.quality(f64::NAN).is_err());
 }
 #[test]fn snapshot_shares_unchanged_branches(){
 let ts:Vec<_>=(0..128).map(|i|Triangle{vertices:[[i as f32*3.,0.,0.],[i as f32*3.+1.,0.,0.],[i as f32*3.,1.,0.]],material:0,object:i}).collect();
 let old=Bvh::with_binned(ts,false).unwrap();let mut next=old.clone();
 next.translate_object(0,[0.,0.,2.]).unwrap();
 assert!(Arc::ptr_eq(&old.paths,&next.paths));assert!(Arc::ptr_eq(&old.objects,&next.objects));
 match (old.root.as_ref().unwrap(),next.root.as_ref().unwrap()){(Node::Branch(_,l,r),Node::Branch(_,a,b))=>assert_ne!(Arc::ptr_eq(l,a),Arc::ptr_eq(r,b)),_=>panic!("expected branches")}
 let o=[0.2,0.2,4.];let d=[0.,0.,-1.];assert_eq!(old.intersect(o,d,0.001,10.).unwrap().t,4.);assert_eq!(next.intersect(o,d,0.001,10.).unwrap().t,2.);
 }
 #[test]fn paged_snapshot_isolation(){
 let ts:Vec<_>=(0..1025).map(|i|Triangle{vertices:[[i as f32*3.,0.,0.],[i as f32*3.+1.,0.,0.],[i as f32*3.,1.,0.]],material:0,object:i}).collect();
 let old=Bvh::with_binned(ts,false).unwrap();let mut next=old.clone();
 next.translate_object(256,[0.,0.,2.]).unwrap();
 assert_eq!(old.triangles.pages.len(),5);
 for i in 0..5{assert_eq!(Arc::ptr_eq(&old.triangles.pages[i],&next.triangles.pages[i]),i!=1);}
 let o=[768.2,0.2,4.];let d=[0.,0.,-1.];assert_eq!(old.intersect(o,d,0.001,10.).unwrap().t,4.);assert_eq!(next.intersect(o,d,0.001,10.).unwrap().t,2.);
 assert_eq!(next.triangles.to_vec().len(),1025);
 }
 #[test]fn flat_snapshot_parity(){
 let ts:Vec<_>=(0..1025).map(|i|Triangle{vertices:[[i as f32*2.,0.,0.],[i as f32*2.+1.,0.,0.],[i as f32*2.,1.,0.]],material:0,object:i}).collect();
 let mut b=Bvh::with_binned(ts,true).unwrap();let f=b.flat_snapshot();
 for i in 0..2050{let o=[i as f32+0.2,0.2,4.];let d=[0.,0.,-1.];assert_eq!(f.occluded(o,d,0.001,10.),b.occluded(o,d,0.001,10.));assert_eq!(f.intersect(o,d,0.001,10.).map(|h|(h.t,h.object)),b.intersect(o,d,0.001,10.).map(|h|(h.t,h.object)));}
 let mut next=f.clone();let v=b.triangles()[0].vertices.map(|p|[p[0],p[1],2.]);next.refit_sparse(&[(0,v)]).unwrap();assert!(next.occluded([0.2,0.2,4.],[0.,0.,-1.],0.001,3.));b.translate_object(0,[0.,0.,2.]).unwrap();assert!(!f.occluded([0.2,0.2,4.],[0.,0.,-1.],0.001,3.));assert!(b.occluded([0.2,0.2,4.],[0.,0.,-1.],0.001,3.));
 }
 #[test]fn empty(){assert!(Bvh::new(vec![]).unwrap().intersect([0.;3],[0.,0.,1.],0.001,100.).is_none());}
}
