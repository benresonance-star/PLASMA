// ABI v1: storage arrays, little-endian host encoding.
struct Triangle { a: vec4<f32>, b: vec4<f32>, c: vec4<f32>, ids: vec4<u32> }
struct Node { lower: vec4<f32>, upper: vec4<f32>, links: vec4<u32> }
struct Material { base_roughness: vec4<f32>, emission: vec3<f32>, flags: u32 }
struct Light { center_half_x: vec4<f32>, radiance_half_z: vec4<f32> }
// Node links: left,right,first,count. count>0 denotes leaf.
// Triangle ids: material,object,reserved,reserved.

struct Ray { origin: vec4<f32>, direction: vec4<f32> }
struct Hit { distance: f32, u: f32, v: f32, triangle: u32 }
@group(0) @binding(0) var<storage,read> triangles: array<Triangle>;
@group(0) @binding(1) var<storage,read> nodes: array<Node>;
@group(0) @binding(2) var<storage,read> indices: array<u32>;
@group(0) @binding(3) var<storage,read> rays: array<Ray>;
@group(0) @binding(4) var<storage,read_write> hits: array<Hit>;
fn box_hit(n:Node,o:vec3<f32>,d:vec3<f32>,limit:f32)->bool {
 var lo=0.0; var hi=limit;
 for(var k=0u;k<3u;k++){
  if abs(d[k])<1e-20 {if o[k]<n.lower[k] || o[k]>n.upper[k]{return false;}}
  else {let a=(n.lower[k]-o[k])/d[k];let b=(n.upper[k]-o[k])/d[k];lo=max(lo,min(a,b));hi=min(hi,max(a,b));if hi<lo{return false;}}
 }
 return true;
}
fn intersect_triangle(i:u32,o:vec3<f32>,d:vec3<f32>,best:Hit)->Hit{
 let t=triangles[i];let e1=t.b.xyz-t.a.xyz;let e2=t.c.xyz-t.a.xyz;
 let p=cross(d,e2);let det=dot(e1,p);
 if abs(det)<1e-8{return best;}
 let inv=1.0/det;let q=o-t.a.xyz;let u=dot(q,p)*inv;
 if u<0.0||u>1.0{return best;}
 let r=cross(q,e1);let v=dot(d,r)*inv;
 if v<0.0||u+v>1.0{return best;}
 let dist=dot(e2,r)*inv;
 if dist<=0.0001||dist>best.distance||(dist==best.distance&&i>=best.triangle){return best;}
 return Hit(dist,u,v,i);
}
@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id:vec3<u32>){
 let i=id.x;if i>=arrayLength(&rays)||i>=arrayLength(&hits){return;}
 let o=rays[i].origin.xyz;let d=rays[i].direction.xyz;
 var best=Hit(rays[i].direction.w,0.0,0.0,0xffffffffu);
 var stack:array<u32,64>;var count=1u;stack[0]=0u;
 if arrayLength(&nodes)==0u{hits[i]=best;return;}
 loop {
  if count==0u{break;}count-=1u;let j=stack[count];
  if j>=arrayLength(&nodes){hits[i]=Hit(-1.0,0.0,0.0,0xfffffffeu);return;}
  let n=nodes[j];if !box_hit(n,o,d,best.distance){continue;}
  if n.links.w>0u{
   for(var k=0u;k<n.links.w;k++){let idx=n.links.z+k;if idx>=arrayLength(&indices){hits[i]=Hit(-1.0,0.0,0.0,0xfffffffeu);return;}let tri=indices[idx];if tri>=arrayLength(&triangles){hits[i]=Hit(-1.0,0.0,0.0,0xfffffffeu);return;}best=intersect_triangle(tri,o,d,best);}
  }else{
   if count>62u{hits[i]=Hit(-1.0,0.0,0.0,0xfffffffeu);return;}
   stack[count]=n.links.x;stack[count+1u]=n.links.y;count+=2u;
  }
 }
 hits[i]=best;
}
