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
