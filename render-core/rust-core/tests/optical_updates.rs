use plasma_render_core::{bvh::Bvh,triangle::Triangle};
fn panel(x:f32,y:f32,z:f32,id:u32)->Triangle{Triangle{vertices:[[x,y,z],[x,y+2.,z],[x,y,z+2.]],material:0,object:id}}
#[test]
fn distant_visibility_after_local_edit(){
 let mut ts=vec![panel(10.,0.,0.,1)];
 for i in 0..32{ts.push(panel(20.+i as f32,10.,10.,i+2));}
 for binned in [false,true]{
 let mut incremental=Bvh::with_binned(ts.clone(),binned).unwrap();
 let origin=[0.,0.5,0.5];let direction=[1.,0.,0.];
 assert!(incremental.occluded(origin,direction,0.001,100.));
 let mut edited=ts.clone();for v in &mut edited[0].vertices{v[1]+=5.;}
 incremental.refit(edited.clone()).unwrap();
 let fresh=Bvh::with_binned(edited,binned).unwrap();
 assert!(!incremental.occluded(origin,direction,0.001,100.));
 for y in 0..20{for z in 0..20{
 let o=[0.,y as f32*0.75,z as f32*0.75];
 assert_eq!(incremental.occluded(o,direction,0.001,100.),fresh.occluded(o,direction,0.001,100.));
 assert_eq!(incremental.intersect(o,direction,0.001,100.).map(|h|(h.t,h.object)),fresh.intersect(o,direction,0.001,100.).map(|h|(h.t,h.object)));
 }}
 incremental.refit(ts.clone()).unwrap();
 assert!(incremental.occluded(origin,direction,0.001,100.));
 }
}

#[test]
fn long_shadow_visibility(){
 let t=Triangle{vertices:[[10.,0.,-2.],[10.,4.,-2.],[10.,0.,2.]],material:0,object:1};
 let mut moved=t.clone();for v in &mut moved.vertices{v[2]+=10.;}
 for binned in [false,true]{
 let mut b=Bvh::with_binned(vec![t.clone()],binned).unwrap();
 let o=[0.,0.1,0.];let d=[1.,0.05,0.];
 assert!(b.occluded(o,d,0.001,100.));
 b.refit(vec![moved.clone()]).unwrap();
 let fresh=Bvh::with_binned(vec![moved.clone()],binned).unwrap();
 assert!(!b.occluded(o,d,0.001,100.));
 assert_eq!(b.occluded(o,d,0.001,100.),fresh.occluded(o,d,0.001,100.));
 }
}
#[test]
fn reflected_ray_sees_off_axis_edit(){
 // Camera ray strikes a diagonal mirror at (2,0,0), reflecting toward +Y.
 let mirror=Triangle{vertices:[[1.,-1.,-2.],[3.,1.,-2.],[2.,0.,2.]],material:0,object:1};
 let target=Triangle{vertices:[[1.,5.,-1.],[3.,5.,-1.],[2.,5.,2.]],material:0,object:2};
 let mut moved=target.clone();for v in &mut moved.vertices{v[0]+=10.;}
 for binned in [false,true]{
 let mut b=Bvh::with_binned(vec![mirror.clone(),target.clone()],binned).unwrap();
 let d=[1.,0.,0.];let h=b.intersect([0.,0.,0.],d,0.001,100.).unwrap();assert_eq!(h.object,1);
 let n=h.normal;let dot=d[0]*n[0]+d[1]*n[1]+d[2]*n[2];
 let reflected=std::array::from_fn(|i|d[i]-2.*dot*n[i]);
 let o=[2.,0.002,0.];
 assert_eq!(b.intersect(o,reflected,0.001,100.).unwrap().object,2);
 b.refit(vec![mirror.clone(),moved.clone()]).unwrap();
 let fresh=Bvh::with_binned(vec![mirror.clone(),moved.clone()],binned).unwrap();
 assert!(b.intersect(o,reflected,0.001,100.).is_none());
 assert_eq!(b.intersect(o,reflected,0.001,100.).map(|h|h.object),fresh.intersect(o,reflected,0.001,100.).map(|h|h.object));
 }
}

fn visible_segment(b:&Bvh,a:[f32;3],c:[f32;3])->bool{
 let d:[f32;3]=std::array::from_fn(|i|c[i]-a[i]);
 let len=d.iter().map(|x|x*x).sum::<f32>().sqrt();
 !b.occluded(a,d.map(|x|x/len),0.001,len-0.001)
}
#[test]
fn doorway_changes_indirect_path(){
 // Prescribed source -> diffuse bounce -> remote receiver path.
 let door=Triangle{vertices:[[5.,-2.,-2.],[5.,4.,-2.],[5.,-2.,4.]],material:0,object:1};
 let mut opened=door;for v in &mut opened.vertices{v[2]+=10.;}
 let source=[1.,2.,0.];let bounce=[2.,0.,0.];let receiver=[9.,1.,0.];
 let transport=|b:&Bvh|if visible_segment(b,source,bounce)&&visible_segment(b,bounce,receiver){0.25f32}else{0.};
 for binned in [false,true]{
 let mut b=Bvh::with_binned(vec![door],binned).unwrap();
 assert_eq!(transport(&b),0.);
 b.refit(vec![opened]).unwrap();
 let fresh=Bvh::with_binned(vec![opened],binned).unwrap();
 assert_eq!(transport(&b),0.25);assert_eq!(transport(&b),transport(&fresh));
 b.refit(vec![door]).unwrap();assert_eq!(transport(&b),0.);
 }
}

#[test]
fn optical_material_changes_invalidate_global_light(){
 use plasma_render_core::invalidation::{Revision,GeometryUpdate,classify};
 let a=Revision{geometry:1,topology:1,materials:1,lighting:1,camera:1,integrator:1,display:1,branch:1};
 // Color, transmission and emission are all optical material revisions.
 for materials in [2,3,4]{
 let p=classify(a,Revision{materials,..a});
 assert_eq!(p.geometry,GeometryUpdate::Reuse);
 assert!(p.reset_accumulation&&p.invalidate_radiance_cache&&p.redraw);
 }
 let p=classify(a,Revision{lighting:2,..a});
 assert_eq!(p.geometry,GeometryUpdate::Reuse);
 assert!(p.reset_accumulation&&p.invalidate_radiance_cache);
}
#[test]
fn optical_branch_and_undo_invalidate(){
 use plasma_render_core::invalidation::{Revision,GeometryUpdate,classify};
 let a=Revision{geometry:1,topology:1,materials:1,lighting:1,camera:1,integrator:1,display:1,branch:1};
 let b=Revision{materials:2,..a};
 for (old,new) in [(a,b),(b,a)]{let p=classify(old,new);assert_eq!(p.geometry,GeometryUpdate::Reuse);assert!(p.reset_accumulation&&p.invalidate_radiance_cache);}
 let p=classify(a,Revision{branch:2,..a});assert_eq!(p.geometry,GeometryUpdate::Rebuild);assert!(p.reset_accumulation&&p.invalidate_radiance_cache);
}

#[test]
fn repeated_architectural_edits_and_undo(){
 let original:Vec<_>=(0..1024).map(|i|panel(2.+(i%16) as f32,3.*((i/16)%8) as f32,3.*(i/128) as f32,i)).collect();
 for binned in [false,true]{
 let mut persistent=Bvh::with_binned(original.clone(),binned).unwrap();
 for shift in [0.,2.5,-3.,8.,0.,8.,0.]{
 let mut edited=original.clone();
 for t in edited.iter_mut().filter(|t|t.object%17==0){for v in &mut t.vertices{v[1]+=shift;}}
 persistent.refit(edited.clone()).unwrap();
 let fresh=Bvh::with_binned(edited,binned).unwrap();
 for i in 0..2048{
 let o=[0.,(i%64) as f32*0.4,(i/64) as f32*0.75];
 let d=[1.,0.013*((i%7) as f32-3.),0.011*((i%5) as f32-2.)];
 let hit=|b:&Bvh|b.intersect(o,d,0.001,100.).map(|h|(h.t,h.object,h.normal,h.barycentric));
 assert_eq!(hit(&persistent),hit(&fresh));
 assert_eq!(persistent.occluded(o,d,0.001,100.),fresh.occluded(o,d,0.001,100.));
 }
 }
 }
}
