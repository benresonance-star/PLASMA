use plasma_render_core::{Rng,power,scene::*};
use std::{io::Write,fs::File};
fn mul(a:V,b:V)->V{std::array::from_fn(|i|a[i]*b[i])}
fn cross(a:V,b:V)->V{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
fn ap1(c:V)->V{[dot(c,[0.613097,0.339523,0.047379]),dot(c,[0.070194,0.916354,0.013452]),dot(c,[0.020616,0.109570,0.869815])]}
fn rgb(c:V)->V{[dot(c,[1.705051,-0.621792,-0.083259]),dot(c,[-0.130257,1.140805,-0.010548]),dot(c,[-0.024003,-0.128969,1.152972])]}
fn light_pdf(t:f32,cos:f32,light:[f32;5])->f32{t*t/(4.*light[3]*light[4]*cos.max(1e-8))}
// Heitz visible GGX normal sampling in the local shading frame.
fn visible_normal(n:V,wo:V,t:V,u:f32,v:f32,alpha:f32)->V{
 let b=cross(n,t);
 let vh=normalize([alpha*dot(wo,t),alpha*dot(wo,b),dot(wo,n)]);
 let lensq=vh[0]*vh[0]+vh[1]*vh[1];
 let t1=if lensq>0.{scale([-vh[1],vh[0],0.],1./lensq.sqrt())}else{[1.,0.,0.]};
 let t2=cross(vh,t1);
 let r=u.sqrt();let phi=2.*std::f32::consts::PI*v;
 let x=r*phi.cos();let mut y=r*phi.sin();let blend=0.5*(1.+vh[2]);
 y=(1.-blend)*(1.-x*x).max(0.).sqrt()+blend*y;
 let h=add(add(scale(t1,x),scale(t2,y)),scale(vh,(1.-x*x-y*y).max(0.).sqrt()));
 let h=normalize([alpha*h[0],alpha*h[1],h[2].max(0.)]);
 normalize(add(add(scale(t,h[0]),scale(b,h[1])),scale(n,h[2])))
}
fn coat_eval(n:V,wo:V,wi:V,c:V,rough:f32,coated:bool,vndf:bool)->(V,f32){
 let pi=std::f32::consts::PI;let nv=dot(n,wo);let nl=dot(n,wi);
 if nv<=0.||nl<=0.{return ([0.;3],0.)}
 if !coated{return (scale(c,1./pi),nl/pi)}
 let h=normalize(add(wo,wi));let nh=dot(n,h).clamp(0.,1.);let vh=dot(wo,h);if vh<=0.{return ([0.;3],0.)}
 let a2=rough.powi(4);let d=a2/(pi*((1.-nh*nh)+a2*nh*nh).powi(2));
 let g=|x:f32|2.*x/(x+(a2+(1.-a2)*x*x).sqrt());
 let f=plasma_render_core::optics::fresnel(vh,1.,1.5);
 let fi=plasma_render_core::optics::fresnel(nv,1.,1.5);
 let fo=plasma_render_core::optics::fresnel(nl,1.,1.5);
 let spec=f*d*g(nv)*g(nl)/(4.*nv*nl);
 (add(scale(c,(1.-fi)*(1.-fo)/pi),[spec;3]),0.5*nl/pi+0.5*if vndf{d*g(nv)/(4.*nv)}else{d*nh/(4.*vh)})
}
fn trace(hit:&impl Fn(V,V)->Hit,blocked:&impl Fn(V,V,f32)->bool,mut o:V,mut v:V,r:&mut Rng,white:bool,light:[f32;5],rough:f32,vndf:bool,sky:bool,sky_mis:bool)->V{trace_portal(hit,blocked,o,v,r,white,light,rough,vndf,sky,sky_mis,None,None,false)}
use plasma_render_core::portal::{Portal,PortalSet};
fn sky_pdf(o:V,d:V,portal:Option<&PortalSet>)->f32{let u=if d[1]>0.{0.5/std::f32::consts::PI}else{0.};portal.map_or(u,|p|0.5*u+0.5*p.pdf(o,d))}
fn trace_portal(hit:&impl Fn(V,V)->Hit,blocked:&impl Fn(V,V,f32)->bool,mut o:V,mut v:V,r:&mut Rng,white:bool,light:[f32;5],rough:f32,vndf:bool,sky:bool,sky_mis:bool,portal:Option<&PortalSet>,guide:Option<&PortalSet>,adaptive_guide:bool)->V{
 trace_observed(hit,blocked,o,v,r,white,light,rough,vndf,sky,sky_mis,portal,guide,adaptive_guide,None,None)
}
fn trace_observed(hit:&impl Fn(V,V)->Hit,blocked:&impl Fn(V,V,f32)->bool,mut o:V,mut v:V,r:&mut Rng,white:bool,light:[f32;5],rough:f32,vndf:bool,sky:bool,sky_mis:bool,portal:Option<&PortalSet>,guide:Option<&PortalSet>,adaptive_guide:bool,mut observer:Option<&mut dyn FnMut(V,V,V)>,learned:Option<(&plasma_render_core::radiance_cache::FrozenGuidance,u64)>)->V{
 let mut th=[1.;3];let mut l=[0.;3];let mut prev=0.;let pi=std::f32::consts::PI;
 let mut observations=[([0.;3],[0.;3],[0.;3],[0.;3]);8];let mut count=0;
 for b in 0..8{
 let h=hit(o,v);if h.t>1e8{if sky&&v[1]>0.{l=add(l,scale(th,if sky_mis&&b>0{power(prev,sky_pdf(o,v,portal))}else{1.}));}break}
 if h.e>0.{if v[1]>0.{l=add(l,scale(th,h.e*if b==0{1.}else{power(prev,light_pdf(h.t,v[1],light))}));}break}
 let c=if white{[0.75;3]}else{ap1(h.c)};let coated=h.m==4&&!white;
 let wo=scale(v,-1.);let n=h.n;let ng=h.ng;
 o=add(add(o,scale(v,h.t)),scale(h.ng,0.002));
 let local=learned.and_then(|(g,rev)|g.lookup(rev,o));let guide=if sky&&local.is_none(){guide}else{None};let gw=guide.map_or(0.,|g|if adaptive_guide{g.guidance_weight(o,n)}else{0.25});let lw=if local.is_some(){0.25}else{0.};let mixture=|p:f32,d:V|if let Some(q)=local{(1.-lw)*p+lw*q.pdf(d) as f32}else{guide.map_or(p,|g|(1.-gw)*p+gw*g.pdf(o,d))};
 if sky&&sky_mis{
 let dir=if let Some(p)=portal.filter(|_|r.next_f32()<0.5){p.sample(o,r.next_f32(),r.next_f32(),r.next_f32())}else{let y=r.next_f32();let phi=2.*pi*r.next_f32();let rad=(1.-y*y).sqrt();[rad*phi.cos(),y,rad*phi.sin()]};let nl=dot(n,dir);let pdf=sky_pdf(o,dir,portal);
 if dir[1]>0.&&pdf>0.&&nl>0.&&dot(ng,dir)>0.&&!blocked(o,dir,1e8){
 let(f,p)=coat_eval(n,wo,dir,c,rough,coated,vndf);let p=mixture(p,dir);
 l=add(l,scale(mul(th,f),nl/pdf*if b==7{1.}else{power(pdf,p)}));
 }}
 if !sky{let lp=[light[0]+(2.*r.next_f32()-1.)*light[3],light[1],light[2]+(2.*r.next_f32()-1.)*light[4]];
 let d=add(lp,scale(o,-1.));let dist=dot(d,d).sqrt();let dir=scale(d,1./dist);let nl=dot(n,dir);
 if nl>0.&&dot(h.ng,dir)>0.&&dir[1]>0.&&!blocked(o,dir,dist-0.003){
 let pdf=light_pdf(dist,dir[1],light);let (f,p)=coat_eval(n,wo,dir,c,rough,coated,vndf);
 l=add(l,scale(mul(th,f),12.*nl/pdf*power(pdf,mixture(p,dir))));
 }}
 if let Some(q)=local.filter(|_|r.next_f32()<lw){v=q.sample(r.next_f32() as f64,r.next_f32(),r.next_f32()).unwrap();}else if let Some(g)=guide.filter(|_|r.next_f32()<gw){v=g.sample(o,r.next_f32(),r.next_f32(),r.next_f32());}else{
 let t=normalize(cross(n,if n[1].abs()>0.9{[1.,0.,0.]}else{[0.,1.,0.]}));
 let phi=2.*pi*r.next_f32();let u=r.next_f32();
 let spec=coated&&r.next_f32()<0.5;
 let z=if spec{((1.-u)/((1.-u)+rough.powi(4)*u)).sqrt()}else{(1.-u).sqrt()};
 let rad=(1.-z*z).max(0.).sqrt();
 let h=if spec&&vndf{visible_normal(n,wo,t,u,phi/(2.*pi),rough*rough)}else{normalize(add(add(scale(t,rad*phi.cos()),scale(cross(n,t),rad*phi.sin())),scale(n,z)))};
 if spec&&dot(wo,h)<=0.{break}
 v=if spec{normalize(add(scale(h,2.*dot(wo,h)),scale(wo,-1.)))}else{h};}
 let nl=dot(n,v);if nl<=0.||dot(ng,v)<=0.{break}
 let(f,p)=coat_eval(n,wo,v,c,rough,coated,vndf);let p=mixture(p,v);if p<=0.{break}prev=p;th=mul(th,scale(f,nl/p));
 if observer.is_some(){observations[count]=(o,v,th,l);count+=1;}
 }if let Some(obs)=observer.as_mut(){for &(p,d,t,base) in &observations[..count]{if t.iter().all(|x|*x>1e-8){let incoming=std::array::from_fn(|i|((l[i]-base[i])/t[i]).max(0.));if incoming.iter().all(|x|x.is_finite()){obs(p,d,incoming);}}}}l
}

fn viewport_demo()->std::io::Result<()>{
 use plasma_render_core::{bvh::Bvh,triangle::Triangle,world_changes::{DerivedScene,SceneRevision,ChangeSet,VertexEdit},persistent::Service,viewport_controller::{Controller,Sampler},viewport_camera::{Camera,Projection},viewport_display::rgba8};
 let mut ts=Vec::new();
 let mut quad=|a:V,b:V,c:V,d:V,object:u32,material:u32|{for vertices in [[a,b,c],[a,c,d]]{ts.push(Triangle{vertices,object,material});}};
 quad([-4.,0.,-3.],[4.,0.,-3.],[4.,0.,3.],[-4.,0.,3.],1,1);
 quad([-4.,3.,-3.],[-4.,3.,3.],[4.,3.,3.],[4.,3.,-3.],2,0);
 quad([-4.,0.,-3.],[-4.,3.,-3.],[4.,3.,-3.],[4.,0.,-3.],3,0);
 quad([-4.,0.,3.],[4.,0.,3.],[4.,3.,3.],[-4.,3.,3.],4,0);
 quad([4.,0.,-3.],[4.,3.,-3.],[4.,3.,3.],[4.,0.,3.],5,0);
 quad([0.,0.,-3.],[0.,3.,-3.],[0.,3.,-0.8],[0.,0.,-0.8],6,0);
 quad([0.,0.,0.8],[0.,3.,0.8],[0.,3.,3.],[0.,0.,3.],7,0);
 quad([0.,2.2,-0.8],[0.,3.,-0.8],[0.,3.,0.8],[0.,2.2,0.8],8,0);
 quad([0.02,0.,-0.8],[0.02,2.2,-0.8],[0.02,2.2,0.8],[0.02,0.,0.8],9,2);
 let door=ts.len()-2;let original=[ts[door].vertices,ts[door+1].vertices];
 let a=SceneRevision{branch:1,topology:1,geometry:1};let mut s=Service::new(DerivedScene::new(Bvh::with_binned(ts,true).unwrap(),a));
 let camera=Camera::new([3.,1.5,2.],[0.,1.2,0.],[0.,1.,0.],Projection::Perspective{vertical_fov:65.}).unwrap();
 let (w,h)=if std::env::var_os("PRC_VIEWPORT_HALF").is_some(){(128usize,96usize)}else{(256usize,192usize)};
 let guide_camera=Camera::new([3.,1.5,2.],[0.,1.2,0.],[0.,1.,0.],Projection::Perspective{vertical_fov:65.}).unwrap();
 let portal=if std::env::var_os("PRC_VIEWPORT_PORTAL").is_some(){Some(PortalSet::new(vec![Portal::new([-4.,0.,-3.],[0.,3.,0.],[0.,0.,6.]).unwrap()]).unwrap())}else{None};let guide=if std::env::var_os("PRC_VIEWPORT_GUIDE").is_some(){Some(PortalSet::new(vec![Portal::new([0.,0.,-0.8],[0.,2.2,0.],[0.,0.,1.6]).unwrap()]).unwrap())}else{None};let seed_offset=std::env::var("PRC_VIEWPORT_SEED").ok().and_then(|s|s.parse::<u32>().ok()).unwrap_or(0);let adaptive_guide=std::env::var_os("PRC_VIEWPORT_ADAPTIVE_GUIDE").is_some();let learning=std::env::var_os("PRC_VIEWPORT_LEARN").is_some();let cache=std::sync::Arc::new(std::sync::Mutex::new((0u64,plasma_render_core::radiance_cache::LearningCache::new(0,0.5,4096).unwrap())));let diagnostic_cache=cache.clone();let sample:Sampler=std::sync::Arc::new(move|scene,i,frame|{
 let hit=|o,d|match scene.bvh().intersect(o,d,0.001,1e9){Some(h)=>{let n=if h.front{h.normal}else{scale(h.normal,-1.)};let c=match h.material{1=>[0.45,0.28,0.15],2=>[0.25,0.32,0.4],_=>[0.75;3]};Hit{t:h.t,n,ng:n,c,e:0.,m:0}},None=>Hit{t:1e9,n:[0.;3],ng:[0.;3],c:[0.;3],e:0.,m:0}};
 let blocked=|o,d,max|scene.bvh().occluded(o,d,0.001,max);let mut r=Rng((i as u32).wrapping_mul(9781).wrapping_add(frame*6271+17).wrapping_add(seed_offset));let (o,d)=camera.ray(w,h,(i%w)as f32+r.next_f32(),(i/w)as f32+r.next_f32()).unwrap();if learning&&i%64==0{let mut records=Vec::new();let result=trace_observed(&hit,&blocked,o,d,&mut r,false,[0.,2.,0.,0.35,0.35],0.15,false,true,true,portal.as_ref(),guide.as_ref(),adaptive_guide,Some(&mut |p,d,l|records.push((p,d,l))),None);let rev=scene.revision().geometry;let mut c=cache.lock().unwrap();if rev>c.0{c.0=rev;c.1.reset(rev);}if rev==c.0{for (p,d,l) in records{let _=c.1.observe(rev,p,d,l);}}result}else{trace_portal(&hit,&blocked,o,d,&mut r,false,[0.,2.,0.,0.35,0.35],0.15,false,true,true,portal.as_ref(),guide.as_ref(),adaptive_guide)}
 });
 let mut c=Controller::new();c.configure(&mut s,1,w,h,1,sample).unwrap();let reference=std::env::var_os("PRC_VIEWPORT_REFERENCE").is_some();if reference{c.budget(1,1024,16).unwrap();}let mut rev=a;let mut baseline=None;
 for (k,name) in ["closed","open","undo"].iter().enumerate(){
 if k>0{let next=SceneRevision{geometry:rev.geometry+1,..rev};let edits=original.iter().enumerate().map(|(j,v)|VertexEdit{object:9,triangle:door+j,vertices:if k==1{v.map(|p|[p[0],p[1],p[2]+1.7])}else{*v}}).collect();s.apply(ChangeSet{base:rev,next,edits}).unwrap();rev=next;}
 let start=std::time::Instant::now();let mut saved=0;
 loop{c.tick(&mut s).unwrap();let n=s.sample_count(1).unwrap();if reference{if n>=512&&saved<512||n>=1024{let f=c.frame(&s,1).unwrap();let mut file=File::create(format!("reference-{name}-{n}spp.hdrbin"))?;for p in &f.pixels{for x in p{file.write_all(&x.to_le_bytes())?;}}let bytes=rgba8(&f.pixels,2.).unwrap();let mut file=File::create(format!("reference-{name}-{n}spp.ppm"))?;write!(file,"P6\n{w} {h}\n255\n")?;for p in bytes.chunks_exact(4){file.write_all(&p[..3])?;}saved=n;eprintln!("REFERENCE {name} spp={n} seconds={}",start.elapsed().as_secs_f64());if n>=1024{break}}}else if n>saved&&(saved==0||n>=16){let f=c.frame(&s,1).unwrap();{let mut hdr=File::create(format!("viewport-{name}-{n}spp-raw.hdrbin"))?;for p in &f.pixels{for x in p{hdr.write_all(&x.to_le_bytes())?;}}}
let bytes=rgba8(&f.pixels,2.).unwrap();let mut file=File::create(format!("viewport-{name}-{}spp.ppm",f.samples))?;write!(file,"P6\n{w} {h}\n255\n")?;for p in bytes.chunks_exact(4){file.write_all(&p[..3])?;}let filter_start=std::time::Instant::now();
 let variance=s.variance(1).unwrap_or_else(||vec![0.1/n as f32;w*h]); // one-sample fallback
 let (guides,ids)=plasma_render_core::viewport_guides::guides_with_ids(s.scene(),&guide_camera,w,h,|m|Some(match m{1=>[0.45,0.28,0.15],2=>[0.25,0.32,0.4],_=>[0.75;3]}),&variance).unwrap();
 let key=plasma_render_core::viewport_filter::Key{view:1,generation:s.generation(1).unwrap(),width:w,height:h,samples:n};
 let mut filter=plasma_render_core::viewport_filter::Filter::new();filter.submit_ids(key,f.pixels.clone(),guides.clone(),Some(ids.clone())).unwrap();
 let filtered=loop{if let Some(result)=filter.poll(key){break result.unwrap()}if filter_start.elapsed().as_secs()>30{return Err(std::io::Error::new(std::io::ErrorKind::TimedOut,"filter timeout"))}std::thread::sleep(std::time::Duration::from_millis(1));};
 {let mut hdr=File::create(format!("viewport-{name}-{n}spp-denoised.hdrbin"))?;for p in &filtered{for x in p{hdr.write_all(&x.to_le_bytes())?;}}}
let bytes=rgba8(&filtered,2.).unwrap();let mut file=File::create(format!("viewport-{name}-{n}spp-denoised.ppm"))?;write!(file,"P6\n{w} {h}\n255\n")?;for p in bytes.chunks_exact(4){file.write_all(&p[..3])?;}
 eprintln!("VIEWPORT_FILTER {name} spp={n} seconds={}",filter_start.elapsed().as_secs_f64());
 let fast_start=std::time::Instant::now();let fast=plasma_render_core::denoise::atrous_separable(&f.pixels,&guides,Some(&ids),w,h,if n<=4{3}else{2}).unwrap();
 eprintln!("VIEWPORT_SEPARABLE {name} spp={n} seconds={}",fast_start.elapsed().as_secs_f64());
 {let mut hdr=File::create(format!("viewport-{name}-{n}spp-separable.hdrbin"))?;for p in &fast{for x in p{hdr.write_all(&x.to_le_bytes())?;}}}
let bytes=rgba8(&fast,2.).unwrap();let mut file=File::create(format!("viewport-{name}-{n}spp-separable.ppm"))?;write!(file,"P6\n{w} {h}\n255\n")?;for p in bytes.chunks_exact(4){file.write_all(&p[..3])?;}
 saved=n;eprintln!("VIEWPORT {name} spp={n} seconds={}",start.elapsed().as_secs_f64());if n>=16{if learning{let c=diagnostic_cache.lock().unwrap();assert_eq!(c.0,rev.geometry);std::fs::write(format!("learning-{name}.csv"),c.1.diagnostics())?;}if k==0{baseline=Some(f.pixels);}else if k==1{assert_ne!(baseline.as_ref().unwrap(),&f.pixels);}else{assert_eq!(baseline.as_ref().unwrap(),&f.pixels);}break}}
 if start.elapsed().as_secs()>if reference{1800}else{180}{return Err(std::io::Error::new(std::io::ErrorKind::TimedOut,"viewport timeout"))}std::thread::sleep(std::time::Duration::from_millis(2));}
 }Ok(())
}

fn main()->std::io::Result<()>{
 if std::env::var_os("PRC_VIEWPORT_DEMO").is_some(){return viewport_demo()}
 let n=std::env::var("PRC_SIZE").ok().and_then(|s|s.parse::<usize>().ok()).unwrap_or(1024).clamp(64,2048);let spp=std::env::var("PRC_SPP").ok().and_then(|s|s.parse::<u32>().ok()).unwrap_or(64).clamp(1,4096);
 let exposure=std::env::var("PRC_EV").ok().and_then(|s|s.parse::<f32>().ok()).filter(|x|x.is_finite()).unwrap_or(-1.).clamp(-8.,8.).exp2();
 let rough=std::env::var("PRC_ROUGHNESS").ok().and_then(|s|s.parse::<f32>().ok()).filter(|x|x.is_finite()).unwrap_or(0.15).clamp(0.05,1.);
 let legacy_shadow=std::env::var_os("PRC_LEGACY_SHADOW").is_some();
 let sky_mis=std::env::var_os("PRC_SKY_MIS").is_some();
 let vndf=std::env::var_os("PRC_VNDF").is_some();
 let adaptive=std::env::args().any(|a|a=="--adaptive");
 let lab=std::env::args().any(|a|a=="--lab");
 let specimen=std::env::var("PRC_SPECIMEN").ok().and_then(|s|s.parse::<usize>().ok()).filter(|&i|i<4);
 let obj=std::env::var_os("PRC_OBJ");
 let parse_vec=|key:&str,default:V|->std::io::Result<V>{match std::env::var(key){Ok(s)=>{let v=s.split(',').map(str::parse::<f32>).collect::<Result<Vec<_>,_>>().map_err(|_|std::io::Error::new(std::io::ErrorKind::InvalidInput,key))?;if v.len()!=3||v.iter().any(|x|!x.is_finite()){return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput,key))}Ok([v[0],v[1],v[2]])},Err(_)=>Ok(default)}};
 let eye=parse_vec("PRC_EYE",[0.,1.6,3.])?;let target=parse_vec("PRC_TARGET",[0.,1.6,0.])?;
 let delta=add(target,scale(eye,-1.));let right_raw=cross(delta,[0.,1.,0.]);
 if obj.is_some()&&(dot(delta,delta)<1e-8||dot(right_raw,right_raw)<1e-8){return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput,"degenerate camera"))}
 let forward=normalize(delta);let right=normalize(right_raw);let up=normalize(cross(right,forward));
 let fov=std::env::var("PRC_FOV").ok().and_then(|x|x.parse::<f32>().ok()).filter(|x|x.is_finite()&&*x>1.&&*x<170.).unwrap_or(60.).to_radians();
 let arch_camera=|uv:[f32;2]|(eye,normalize(add(forward,scale(add(scale(right,uv[0]),scale(up,-uv[1])),(fov*0.5).tan()))));
 let light=if !lab{[0.,2.,0.,0.35,0.35]}else if std::env::var("PRC_LIGHT").as_deref()==Ok("strip"){[0.,1.45,0.65,0.12,0.8]}else if std::env::var("PRC_LIGHT").as_deref()==Ok("grazing"){[-1.1,0.85,0.15,0.18,0.65]}else{[0.,1.9,0.45,0.85,0.55]};
 let build_start=std::time::Instant::now();
 let mut mesh=if let Some(path)=&obj{plasma_render_core::mesh_scene::MeshScene::from_obj(std::path::Path::new(path))?}else if lab{plasma_render_core::mesh_scene::MeshScene::laboratory(light,specimen)}else{plasma_render_core::mesh_scene::MeshScene::cornell()};
 let build_seconds=build_start.elapsed().as_secs_f64();
 if let Some(path)=std::env::var_os("PRC_REFIT_OBJ") {let start=std::time::Instant::now();mesh.refit_obj(std::path::Path::new(&path))?;eprintln!("OBJ refit including parse seconds={:.6}",start.elapsed().as_secs_f64());}
 let use_mesh=obj.is_some()||std::env::args().any(|a|a=="--mesh");
 let hit=|o,v|if use_mesh||lab{mesh.hit(o,v)}else{cornell(o,v)};
 let blocked=|o,v,max|if legacy_shadow{hit(o,v).t<max}else if use_mesh||lab{mesh.occluded(o,v,max)}else{cornell(o,v).t<max};
 let workers=std::env::var("PRC_THREADS").ok().and_then(|s|s.parse::<usize>().ok()).filter(|&n|n>0).unwrap_or_else(||std::thread::available_parallelism().map_or(1,|n|n.get())).min(n);
 let progressive=std::env::args().any(|a|a=="--progressive");
 let passes=if progressive{let mut p=vec![4,16,64];p.retain(|&x|x<spp);p.push(spp);p}else{vec![spp]};
 for white in [false,true]{if white&&std::env::var_os("PRC_MATERIAL_ONLY").is_some(){continue} let mut accumulation=vec![plasma_render_core::denoise::Pixel::default();n*n];for &spp in &passes{
 let start=std::time::Instant::now();
 let mut pixels=vec![0u8;n*n*3];
 let rows=(n+workers-1)/workers;
 let totals=std::sync::Mutex::new((0u64,0u64));
 std::thread::scope(|scope|{for (chunk,(buf,acc)) in pixels.chunks_mut(rows*n*3).zip(accumulation.chunks_mut(rows*n)).enumerate(){let hit=&hit;let blocked=&blocked;let totals=&totals;let obj=&obj;let arch_camera=&arch_camera;scope.spawn(move ||{
 let rays=std::cell::Cell::new(0u64);let mut samples=0u64;let counted_blocked=|o,v,max|{rays.set(rays.get()+1);blocked(o,v,max)};
 let counted_hit=|o,v|{rays.set(rays.get()+1);hit(o,v)};
 for (local,pixel) in buf.chunks_exact_mut(3).enumerate(){let y=chunk*rows+local/n;let x=local%n;


 let state=&mut acc[local];let initial=state.count;let mut sum=state.sum;let mut count=state.count;let mut mean=state.mean;let mut m2=state.m2;for frame in count..spp{
 let mut r=Rng(((y*n+x) as u32).wrapping_mul(9781).wrapping_add(frame*6271+17));
 let uv=[(x as f32+r.next_f32())/n as f32*2.-1.,(y as f32+r.next_f32())/n as f32*2.-1.];
 let(o,v)=if obj.is_some(){arch_camera(uv)}else if lab{let o=if specimen.is_some(){[0.,0.95,1.35]}else{[0.,1.65,2.45]};let forward=normalize(add([0.,0.30,0.],scale(o,-1.)));let up=normalize(cross([1.,0.,0.],forward));(o,normalize(add(add(forward,[uv[0]*0.40,0.,0.]),scale(up,-uv[1]*0.40))))}else{camera(uv)};
 let sample=trace(&counted_hit,&counted_blocked,o,v,&mut r,white,light,rough,vndf,obj.is_some(),sky_mis);sum=add(sum,sample);count+=1;
 let lum=dot(sample,[0.272229,0.674082,0.053689]);let delta=lum-mean;mean+=delta/count as f32;m2+=delta*(lum-mean);
 if adaptive&&count>=32&&count%8==0{let se=(m2/((count-1) as f32*count as f32)).sqrt();if se<0.005+0.03*mean.abs(){break}}
 }
 let p=rgb(scale(sum,exposure/count as f32)).map(|x|{let x=x.max(0.);let m=x/(1.+x);let s=if m<=0.0031308{12.92*m}else{1.055*m.powf(1./2.4)-0.055};(s*255.+0.5) as u8});pixel.copy_from_slice(&p);state.sum=sum;state.count=count;state.mean=mean;state.m2=m2;samples+=(count-initial) as u64;
 }
 let mut t=totals.lock().unwrap();t.0+=samples;t.1+=rays.get();
 });}});
 if std::env::var_os("PRC_HDR").is_some(){let mut f=File::create(if white{"white-linear.f32"}else{"material-linear.f32"})?;for a in &accumulation{for v in a.sum{f.write_all(&(v/a.count.max(1) as f32).to_le_bytes())?;}}}
 let seconds=start.elapsed().as_secs_f64();let (samples,rays)=totals.into_inner().unwrap();
 if std::env::var_os("PRC_DENOISE").is_some(){
 let ds=std::time::Instant::now();
 let mut guides=Vec::with_capacity(n*n);let mut linear=Vec::with_capacity(n*n);
 for (i,a) in accumulation.iter().enumerate(){let x=i%n;let y=i/n;let uv=[(x as f32+0.5)/n as f32*2.-1.,(y as f32+0.5)/n as f32*2.-1.];
 let(o,v)=if obj.is_some(){arch_camera(uv)}else if lab{let o=if specimen.is_some(){[0.,0.95,1.35]}else{[0.,1.65,2.45]};let forward=normalize(add([0.,0.30,0.],scale(o,-1.)));let up=normalize(cross([1.,0.,0.],forward));(o,normalize(add(add(forward,[uv[0]*0.40,0.,0.]),scale(up,-uv[1]*0.40))))}else{camera(uv)};
 let h=hit(o,v);let variance=if a.count>1{a.m2/((a.count-1) as f32*a.count as f32)}else{1.};
 guides.push(plasma_render_core::denoise::Guide{normal:h.n,albedo:if white{[0.75;3]}else{ap1(h.c)},depth:h.t,variance});
 linear.push(scale(a.sum,1./a.count.max(1) as f32));}
 if std::env::var_os("PRC_GUIDES").is_some(){
 for (name,values) in [("radiance",linear.clone()),("albedo",guides.iter().map(|g|g.albedo).collect::<Vec<V>>()),("normal",guides.iter().map(|g|g.normal).collect::<Vec<V>>())]{
 let mut f=File::create(format!("{}-{}-{}spp.pfm",if white{"white"}else{"material"},name,spp))?;
 write!(f,"PF\n{} {}\n-1.0\n",n,n)?;
 for row in values.chunks_exact(n).rev(){for v in row{for c in v{f.write_all(&c.to_le_bytes())?;}}}
 }
 }
 let filtered=plasma_render_core::denoise::atrous(&linear,&guides,n,n,3).map_err(|e|std::io::Error::new(std::io::ErrorKind::InvalidData,e))?;
 let mut f=File::create(format!("{}-denoised-{}spp.ppm",if white{"white"}else{"material"},spp))?;
 write!(f,"P6\n{} {}\n255\n",n,n)?;
 let mut out=Vec::with_capacity(n*n*3);for v in filtered{out.extend(rgb(scale(v,exposure)).map(|x|{let x=x.max(0.);let m=x/(1.+x);let s=if m<=0.0031308{12.92*m}else{1.055*m.powf(1./2.4)-0.055};(s*255.+0.5) as u8}));}f.write_all(&out)?;
 eprintln!("denoise including guides seconds={:.3}",ds.elapsed().as_secs_f64());
 }
 let mut metrics=std::fs::OpenOptions::new().create(true).append(true).open("performance.jsonl")?;
 writeln!(metrics,r#"{{"width":{},"height":{},"white":{},"spp_limit":{},"workers":{},"build_seconds":{},"render_seconds":{},"samples":{},"rays":{},"samples_per_second":{},"rays_per_second":{},"roughness":{},"adaptive":{},"lab":{}}}"#,n,n,white,spp,workers,build_seconds,seconds,samples,rays,samples as f64/seconds,rays as f64/seconds,rough,adaptive,lab)?;
 let mut f=File::create(if white{"white.ppm"}else{"material.ppm"})?;
 write!(f,"P6\n{} {}\n255\n",n,n)?;f.write_all(&pixels)?;
 if progressive{std::fs::copy(if white{"white.ppm"}else{"material.ppm"},format!("{}-{}spp.ppm",if white{"white"}else{"material"},spp))?;}
 eprintln!("white={} spp={} workers={} seconds={:.3}",white,spp,workers,start.elapsed().as_secs_f64());
 }}Ok(())
}

#[cfg(test)]
mod persistent_optical_tests{
 use super::*;
 use plasma_render_core::{bvh::Bvh,triangle::Triangle,world_changes::{DerivedScene,SceneRevision,ChangeSet,VertexEdit},persistent::Service};
 #[test]
 fn persistent_path_tracer_batches(){
 let vertices=[[-4.,0.,-4.],[4.,0.,-4.],[-4.,0.,4.]];
 let a=SceneRevision{branch:1,topology:1,geometry:1};
 let make=|v,rev|Service::new(DerivedScene::new(Bvh::with_binned(vec![Triangle{vertices:v,material:0,object:1}],false).unwrap(),rev));
 let sample=|scene:&DerivedScene,i:usize,frame:u32|{
 let hit=|o,d|match scene.bvh().intersect(o,d,0.001,1e9){Some(h)=>{let n=if h.front{h.normal}else{scale(h.normal,-1.)};Hit{t:h.t,n,ng:n,c:[0.75;3],e:0.,m:0}},None=>Hit{t:1e9,n:[0.;3],ng:[0.;3],c:[0.;3],e:0.,m:0}};
 let blocked=|o,d,max|scene.bvh().occluded(o,d,0.001,max);
 let mut r=Rng((i as u32).wrapping_mul(9781).wrapping_add(frame*6271+17));
 let d=normalize([(i%16) as f32*0.05-0.4,-1.,(i/16) as f32*0.05-0.4]);
 trace(&hit,&blocked,[0.,2.,0.],d,&mut r,false,[0.,2.,0.,0.35,0.35],0.15,false,true,true)
 };
 let mut s=make(vertices,a);s.configure(1,16,16,1).unwrap();let start=std::time::Instant::now();
 s.render_batch(1,4,sample).unwrap();s.render_batch(1,4,sample).unwrap();let original=s.image(1).unwrap();
 let mut fresh=make(vertices,a);fresh.configure(1,16,16,1).unwrap();fresh.render_batch(1,8,sample).unwrap();
 for (x,y) in original.1.iter().zip(fresh.image(1).unwrap().1){for i in 0..3{assert!((x[i]-y[i]).abs()<1e-6);}}
 let moved=vertices.map(|p|[p[0]+20.,p[1],p[2]]);let b=SceneRevision{geometry:2,..a};
 s.apply(ChangeSet{base:a,next:b,edits:vec![VertexEdit{object:1,triangle:0,vertices:moved}]}).unwrap();s.render_batch(1,8,sample).unwrap();
 let mut edited=make(moved,b);edited.configure(1,16,16,1).unwrap();edited.render_batch(1,8,sample).unwrap();assert_eq!(s.image(1),edited.image(1));assert_ne!(s.image(1).unwrap().1,original.1);
 s.apply(ChangeSet{base:b,next:SceneRevision{geometry:3,..a},edits:vec![VertexEdit{object:1,triangle:0,vertices}]}).unwrap();s.render_batch(1,4,sample).unwrap();s.render_batch(1,4,sample).unwrap();assert_eq!(s.image(1).unwrap(),original);
 eprintln!("persistent optical fixture elapsed seconds={:.6}",start.elapsed().as_secs_f64());
 }

 #[test]fn flat_optical_transaction_parity(){
 use plasma_render_core::{surface_map::{SurfaceMap,Element,Surface},world_adapter::ElementUpdate};
 let a=SceneRevision{branch:1,topology:1,geometry:1};let b=SceneRevision{geometry:2,..a};let c=SceneRevision{geometry:3,..a};
 let v=[[-4.,0.,-4.],[4.,0.,-4.],[-4.,0.,4.]];
 let elements=vec![Element{id:"slab".into(),surfaces:vec![Surface{id:"top".into(),assembly:Some("floor".into()),material:"neutral".into(),triangles:vec![v]}]}];
 let (_,adapter,scene)=SurfaceMap::snapshot(a,elements,vec!["neutral".into()]).unwrap();
 let mut s=Service::new(scene);s.configure(1,16,16,1).unwrap();
 let render=|scene:&DerivedScene,flat:bool|{let f=scene.bvh().flat_snapshot();let mut out=Vec::new();for i in 0..256{let mut sum=[0.;3];for frame in 0..8{
 let hit=|o,d|match if flat{f.intersect(o,d,0.001,1e9)}else{scene.bvh().intersect(o,d,0.001,1e9)}{Some(h)=>{let n=if h.front{h.normal}else{scale(h.normal,-1.)};Hit{t:h.t,n,ng:n,c:[0.75;3],e:0.,m:0}},None=>Hit{t:1e9,n:[0.;3],ng:[0.;3],c:[0.;3],e:0.,m:0}};
 let blocked=|o,d,max|if flat{f.occluded(o,d,0.001,max)}else{scene.bvh().occluded(o,d,0.001,max)};
 let mut r=Rng((i as u32).wrapping_mul(9781).wrapping_add(frame*6271+17));let d=normalize([(i%16)as f32*0.05-0.4,-1.,(i/16)as f32*0.05-0.4]);let q=trace(&hit,&blocked,[0.,2.,0.],d,&mut r,false,[0.,2.,0.,0.35,0.35],0.15,false,true,true);for k in 0..3{sum[k]+=q[k];}
 }out.push(sum);}out};
 let original=render(s.scene(),false);assert_eq!(original,render(s.scene(),true));
 let update=|vertices|vec![ElementUpdate{id:"slab".into(),vertices:vec![vertices]}];
 s.apply(adapter.transaction(a,b,update(v.map(|p|[p[0]+20.,p[1],p[2]]))).unwrap()).unwrap();
 let edited=render(s.scene(),false);assert_ne!(original,edited);assert_eq!(edited,render(s.scene(),true));
 s.apply(adapter.transaction(b,c,update(v)).unwrap()).unwrap();assert_eq!(original,render(s.scene(),true));assert_eq!(original,render(s.scene(),false));
 }
}
