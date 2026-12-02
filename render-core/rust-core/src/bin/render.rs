use plasma_render_core::{Rng,power,scene::*};
use std::{io::Write,fs::File};
fn mul(a:V,b:V)->V{std::array::from_fn(|i|a[i]*b[i])}
fn cross(a:V,b:V)->V{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
fn ap1(c:V)->V{[dot(c,[0.613097,0.339523,0.047379]),dot(c,[0.070194,0.916354,0.013452]),dot(c,[0.020616,0.109570,0.869815])]}
fn rgb(c:V)->V{[dot(c,[1.705051,-0.621792,-0.083259]),dot(c,[-0.130257,1.140805,-0.010548]),dot(c,[-0.024003,-0.128969,1.152972])]}
fn light_pdf(t:f32,cos:f32,light:[f32;5])->f32{t*t/(4.*light[3]*light[4]*cos.max(1e-8))}
fn trace(hit:&impl Fn(V,V)->Hit,mut o:V,mut v:V,r:&mut Rng,white:bool,light:[f32;5])->V{
 let mut th=[1.;3];let mut l=[0.;3];let mut prev=0.;let mut delta_path=true;let pi=std::f32::consts::PI;
 for b in 0..8{
 let h=hit(o,v);if h.t>1e8{break}
 if h.e>0.{l=add(l,scale(th,h.e*if b==0||delta_path{1.}else{power(prev,light_pdf(h.t,v[1],light))}));break}
 let mut c=if white{[0.75;3]}else{ap1(h.c)};
 let coated=h.m==4&&!white;
 let f=if coated{plasma_render_core::optics::fresnel(dot(h.n,v).abs(),1.,1.5)}else{0.};
 o=add(add(o,scale(v,h.t)),scale(h.n,0.002));
 let lp=[light[0]+(2.*r.next_f32()-1.)*light[3],light[1],light[2]+(2.*r.next_f32()-1.)*light[4]];
 let d=add(lp,scale(o,-1.));let dist=dot(d,d).sqrt();let dir=scale(d,1./dist);let nl=dot(h.n,dir);
 if nl>0.&&dir[1]>0.&&hit(o,dir).t>=dist-0.003{
 let pdf=light_pdf(dist,dir[1],light);let exit=if coated{1.-plasma_render_core::optics::fresnel(nl,1.,1.5)}else{1.};l=add(l,scale(mul(th,c),12.*nl*(1.-f)*exit/(pi*pdf)*power(pdf,(1.-f)*nl/pi)));
 }
 if coated&&r.next_f32()<f{v=add(v,scale(h.n,-2.*dot(v,h.n)));delta_path=true;continue}
 let rad=r.next_f32().sqrt();let phi=2.*pi*r.next_f32();
 let t=normalize(cross(h.n,if h.n[1].abs()>0.9{[1.,0.,0.]}else{[0.,1.,0.]}));
 v=normalize(add(add(scale(t,rad*phi.cos()),scale(cross(h.n,t),rad*phi.sin())),scale(h.n,(1.-rad*rad).sqrt())));
 let nl=dot(h.n,v).max(0.);if coated{c=scale(c,1.-plasma_render_core::optics::fresnel(nl,1.,1.5));}prev=(1.-f)*nl/pi;delta_path=false;th=mul(th,c);
 }l
}
fn main()->std::io::Result<()>{
 let n=std::env::var("PRC_SIZE").ok().and_then(|s|s.parse::<usize>().ok()).unwrap_or(1024).clamp(64,2048);let spp=std::env::var("PRC_SPP").ok().and_then(|s|s.parse::<u32>().ok()).unwrap_or(64).clamp(1,4096);
 let exposure=std::env::var("PRC_EV").ok().and_then(|s|s.parse::<f32>().ok()).filter(|x|x.is_finite()).unwrap_or(-1.).clamp(-8.,8.).exp2();
 let adaptive=std::env::args().any(|a|a=="--adaptive");
 let lab=std::env::args().any(|a|a=="--lab");
 let specimen=std::env::var("PRC_SPECIMEN").ok().and_then(|s|s.parse::<usize>().ok()).filter(|&i|i<4);
 let light=if !lab{[0.,2.,0.,0.35,0.35]}else if std::env::var("PRC_LIGHT").as_deref()==Ok("grazing"){[-1.1,0.85,0.15,0.18,0.65]}else{[0.,1.9,0.45,0.85,0.55]};
 let mesh=if lab{plasma_render_core::mesh_scene::MeshScene::laboratory(light,specimen)}else{plasma_render_core::mesh_scene::MeshScene::cornell()};
 let use_mesh=std::env::args().any(|a|a=="--mesh");
 let hit=|o,v|if use_mesh||lab{mesh.hit(o,v)}else{cornell(o,v)};
 let workers=std::env::var("PRC_THREADS").ok().and_then(|s|s.parse::<usize>().ok()).filter(|&n|n>0).unwrap_or_else(||std::thread::available_parallelism().map_or(1,|n|n.get())).min(n);
 let progressive=std::env::args().any(|a|a=="--progressive");
 let passes=if progressive{let mut p=vec![4,16,64];p.retain(|&x|x<spp);p.push(spp);p}else{vec![spp]};
 for spp in passes{for white in [false,true]{
 let start=std::time::Instant::now();
 let mut pixels=vec![0u8;n*n*3];
 let rows=(n+workers-1)/workers;
 std::thread::scope(|scope|{for (chunk,buf) in pixels.chunks_mut(rows*n*3).enumerate(){let hit=&hit;scope.spawn(move ||{
 for (local,pixel) in buf.chunks_exact_mut(3).enumerate(){let y=chunk*rows+local/n;let x=local%n;


 let mut sum=[0.;3];let mut count=0u32;let mut mean=0.;let mut m2=0.;for frame in 0..spp{
 let mut r=Rng(((y*n+x) as u32).wrapping_mul(9781).wrapping_add(frame*6271+17));
 let uv=[(x as f32+r.next_f32())/n as f32*2.-1.,(y as f32+r.next_f32())/n as f32*2.-1.];
 let(o,v)=if lab{let o=if specimen.is_some(){[0.,0.95,1.35]}else{[0.,1.65,2.45]};let forward=normalize(add([0.,0.30,0.],scale(o,-1.)));let up=normalize(cross([1.,0.,0.],forward));(o,normalize(add(add(forward,[uv[0]*0.40,0.,0.]),scale(up,-uv[1]*0.40))))}else{camera(uv)};
 let sample=trace(hit,o,v,&mut r,white,light);sum=add(sum,sample);count+=1;
 let lum=dot(sample,[0.272229,0.674082,0.053689]);let delta=lum-mean;mean+=delta/count as f32;m2+=delta*(lum-mean);
 if adaptive&&count>=32&&count%8==0{let se=(m2/((count-1) as f32*count as f32)).sqrt();if se<0.005+0.03*mean.abs(){break}}
 }
 let p=rgb(scale(sum,exposure/count as f32)).map(|x|{let x=x.max(0.);let m=x/(1.+x);let s=if m<=0.0031308{12.92*m}else{1.055*m.powf(1./2.4)-0.055};(s*255.+0.5) as u8});pixel.copy_from_slice(&p);
 }
 });}});
 let mut f=File::create(if white{"white.ppm"}else{"material.ppm"})?;
 write!(f,"P6\n{} {}\n255\n",n,n)?;f.write_all(&pixels)?;
 if progressive{std::fs::copy(if white{"white.ppm"}else{"material.ppm"},format!("{}-{}spp.ppm",if white{"white"}else{"material"},spp))?;}
 eprintln!("white={} spp={} workers={} seconds={:.3}",white,spp,workers,start.elapsed().as_secs_f64());
 }}Ok(())
}
