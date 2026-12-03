use crate::{scene::{V,Hit},triangle::Triangle,bvh::Bvh};
const NORMAL_STEPS:usize=4096;
fn ribbon_normal(px:f32,side:f32)->V{
 let mut u=px;for _ in 0..5{let slope=1.2*(4.*u).cos();u=px+side*0.018*slope/(1.+slope*slope).sqrt();}
 crate::scene::normalize([-1.2*(4.*u).cos(),1.,0.])
}
struct NormalCache{values:[Vec<V>;2]}
impl NormalCache{
 fn new()->Self{Self{values:[-1.,1.].map(|side|(0..=NORMAL_STEPS).map(|i|ribbon_normal(-1.03+2.06*i as f32/NORMAL_STEPS as f32,side)).collect())}}
 fn get(&self,px:f32,side:f32)->V{
 if !(-1.03..=1.03).contains(&px){return ribbon_normal(px,side)}
 let f=((px+1.03)/2.06*NORMAL_STEPS as f32).clamp(0.,NORMAL_STEPS as f32);
 let i=(f as usize).min(NORMAL_STEPS-1);let a=f-i as f32;let row=&self.values[usize::from(side>0.)];
 crate::scene::normalize(std::array::from_fn(|k|row[i][k]*(1.-a)+row[i+1][k]*a))
 }
}
pub struct MeshScene{bvh:Bvh,materials:Vec<(V,f32)>,ribbon_transform:Option<(f32,f32,f32)>,normal_cache:Option<NormalCache>}
fn quad(ts:&mut Vec<Triangle>,a:V,b:V,c:V,d:V,m:u32,id:u32){
 for vertices in [[a,b,c],[a,c,d]]{ts.push(Triangle{vertices,material:m,object:id});}
}
fn face(ts:&mut Vec<Triangle>,lo:V,hi:V,k:usize,positive:bool,m:u32,id:u32){
 let u=(k+1)%3;let v=(k+2)%3;
 let mut a=lo;a[k]=if positive{hi[k]}else{lo[k]};
 let mut b=a;b[u]=hi[u];let mut c=b;c[v]=hi[v];let mut d=a;d[v]=hi[v];
 if positive{quad(ts,a,b,c,d,m,id)}else{quad(ts,a,d,c,b,m,id)}
}
impl MeshScene{
 fn obj_triangles(path:&std::path::Path)->std::io::Result<Vec<Triangle>>{
 use std::io::{BufRead,BufReader,Error,ErrorKind};
 let bad=||Error::new(ErrorKind::InvalidData,"invalid or unsupported OBJ geometry");
 let mut vertices:Vec<V>=Vec::new();let mut triangles=Vec::new();
 for line in BufReader::new(std::fs::File::open(path)?).lines(){
 let line=line?;let mut words=line.split('#').next().unwrap_or("").split_whitespace();
 match words.next(){
 Some("v")=>{let mut p=[0.;3];for x in &mut p{*x=words.next().ok_or_else(bad)?.parse::<f32>().map_err(|_|bad())?;if !x.is_finite(){return Err(bad())}}vertices.push(p);}
 Some("f")=>{let mut ids=Vec::new();for w in words{let i=w.split('/').next().ok_or_else(bad)?.parse::<i64>().map_err(|_|bad())?;let j=if i<0{vertices.len() as i64+i}else{i-1};if i==0||j<0||j>=vertices.len() as i64{return Err(bad())}ids.push(j as usize);}
 if ids.len()!=3{return Err(Error::new(ErrorKind::InvalidData,"OBJ must be triangulated before import"));}
 let p=[vertices[ids[0]],vertices[ids[1]],vertices[ids[2]]];triangles.push(Triangle{vertices:p,material:0,object:1});}
 _=>{}
 }}
 if triangles.is_empty(){return Err(bad())}
 Ok(triangles)
 }
 pub fn refit_obj(&mut self,path:&std::path::Path)->std::io::Result<()> {
 if self.ribbon_transform.is_some()||self.materials.len()!=1{return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput,"not a neutral OBJ scene"))}
 self.bvh.refit(Self::obj_triangles(path)?).map_err(|_|std::io::Error::new(std::io::ErrorKind::InvalidData,"incompatible refit"))
 }
 pub fn from_obj(path:&std::path::Path)->std::io::Result<Self>{
 let bvh=Bvh::new(Self::obj_triangles(path)?).map_err(|_|std::io::Error::new(std::io::ErrorKind::InvalidData,"invalid BVH"))?;
 Ok(Self{bvh,materials:vec![([0.75;3],0.)],ribbon_transform:None,normal_cache:None})
 }

 pub fn cornell()->Self{
 let mut t=Vec::new();
 let lo=[-1.,0.,-1.];let hi=[1.,2.,1.];
 face(&mut t,[lo[0],0.,lo[2]],[hi[0],0.,hi[2]],1,true,0,0);
 face(&mut t,[-1.,2.,-1.],[1.,2.,-0.35],1,false,0,1);
 face(&mut t,[-1.,2.,0.35],[1.,2.,1.],1,false,0,1);
 face(&mut t,[-1.,2.,-0.35],[-0.35,2.,0.35],1,false,0,1);
 face(&mut t,[0.35,2.,-0.35],[1.,2.,0.35],1,false,0,1);
 face(&mut t,[-0.35,2.,-0.35],[0.35,2.,0.35],1,false,3,1);
 face(&mut t,[-1.,0.,-1.],[-1.,2.,1.],0,true,1,2);
 face(&mut t,[1.,0.,-1.],[1.,2.,1.],0,false,2,3);
 face(&mut t,[-1.,0.,-1.],[1.,2.,-1.],2,true,0,4);
 for (id,(lo,hi)) in [([-0.75,0.,-0.15],[-0.15,0.65,0.5]),([0.15,0.,-0.65],[0.75,1.25,0.])].into_iter().enumerate(){
 for k in 0..3{for p in [false,true]{face(&mut t,lo,hi,k,p,0,id as u32+5);}}
 }
 Self{bvh:Bvh::new(t).unwrap(),materials:vec![([0.75;3],0.),([0.75,0.08,0.06],0.),([0.08,0.65,0.12],0.),([0.75;3],12.)],ribbon_transform:None,normal_cache:None}
 }
 pub fn laboratory(light:[f32;5],specimen:Option<usize>)->Self{
 let mut t=Vec::new();let mut ribbon_transform=None;
 face(&mut t,[-3.,0.,-1.],[3.,0.,3.],1,true,0,0);
 face(&mut t,[light[0]-light[3],light[1],light[2]-light[4]],[light[0]+light[3],light[1],light[2]+light[4]],1,false,3,1);
 face(&mut t,[-3.,0.,-1.],[3.,3.,-1.],2,true,0,2);
 for (i,mesh) in [crate::specimens::ribbon(4,10),crate::specimens::wedge(0,11),crate::specimens::leaf(0,12),crate::specimens::recessed(0,13)].into_iter().enumerate(){
 if specimen.is_some()&&specimen!=Some(i){continue}
 let mut lo=[f32::INFINITY;3];let mut hi=[f32::NEG_INFINITY;3];
 for tri in &mesh{for p in tri.vertices{for k in 0..3{lo[k]=lo[k].min(p[k]);hi[k]=hi[k].max(p[k]);}}}
 let x=if specimen.is_some(){0.}else if i%2==0{-0.45}else{0.45};let z=if specimen.is_some(){0.}else if i<2{0.45}else{-0.45};
 let scale=0.70/(hi[0]-lo[0]).max(hi[2]-lo[2]);
 let top=0.18;
 if i==0{ribbon_transform=Some((x,scale,(lo[0]+hi[0])*0.5));}
 for mut tri in mesh{for p in &mut tri.vertices{p[0]=(p[0]-(lo[0]+hi[0])*0.5)*scale+x;p[1]=(p[1]-lo[1])*scale+top;p[2]=(p[2]-(lo[2]+hi[2])*0.5)*scale+z;}t.push(tri);}
 let a=[x-0.39,0.,z-0.39];let b=[x+0.39,top,z+0.39];
 for k in 0..3{for positive in [false,true]{face(&mut t,a,b,k,positive,0,20+i as u32);}}
 }
 Self{bvh:Bvh::new(t).unwrap(),materials:vec![([0.75;3],0.),([0.75;3],0.),([0.75;3],0.),([0.75;3],12.),([0.22,0.08,0.035],0.)],ribbon_transform,normal_cache:if ribbon_transform.is_some()&&std::env::var_os("PRC_NORMAL_CACHE").is_some(){Some(NormalCache::new())}else{None}}
 }
 pub fn occluded(&self,o:V,d:V,max:f32)->bool{self.bvh.occluded(o,d,0.001,max)}
 pub fn hit(&self,o:V,d:V)->Hit{
 if let Some(h)=self.bvh.intersect(o,d,0.001,1e9){let(c,e)=self.materials[h.material as usize];let ng=if h.front{h.normal}else{crate::scene::scale(h.normal,-1.)};let mut n=ng;
 if h.object==10&&ng[1].abs()>0.4{if let Some((x,s,center))=self.ribbon_transform{let px=(o[0]+d[0]*h.t-x)/s+center;let side=h.normal[1].signum();let candidate=if let Some(cache)=&self.normal_cache{cache.get(px,side)}else{ribbon_normal(px,side)};let candidate=crate::scene::scale(candidate,ng[1].signum());if crate::scene::dot(candidate,ng)>0.99&&crate::scene::dot(candidate,d)<0.{n=candidate;}}}
 Hit{t:h.t,n,ng,c,e,m:if h.material==4{4}else{0}}}else{Hit{t:1e9,n:[0.;3],ng:[0.;3],c:[0.;3],e:0.,m:0}}
 }
}
#[cfg(test)]mod tests{
 use super::*;use crate::scene::{cornell,camera};
 #[test]fn cache_accuracy(){let c=NormalCache::new();for side in [-1.,1.]{for i in 0..20000{let x=-1.03+2.06*(i as f32+0.37)/20000.;let a=c.get(x,side);let b=ribbon_normal(x,side);for k in 0..3{assert!((a[k]-b[k]).abs()<0.00002);}}}}
 #[test]fn primary_parity(){let m=MeshScene::cornell();for y in 0..31{for x in 0..31{let(o,d)=camera([(x as f32+0.37)/31.*2.-1.,(y as f32+0.61)/31.*2.-1.]);let a=cornell(o,d);let b=m.hit(o,d);assert!((a.t-b.t).abs()<0.01,"distance {:?} {:?}",a,b);}}}
}
