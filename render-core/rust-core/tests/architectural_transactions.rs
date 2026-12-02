use plasma_render_core::{persistent::Service,scene::V,surface_map::{Element,Surface,SurfaceMap},world_adapter::ElementUpdate,world_changes::SceneRevision};
fn panel(x:f32,z:f32)->Vec<[V;3]>{vec![[[x,0.,z],[x+1.,0.,z],[x,2.,z]],[[x+1.,0.,z],[x+1.,2.,z],[x,2.,z]]]}
fn element(id:&str,x:f32)->Element{Element{id:id.into(),surfaces:vec![Surface{id:"face".into(),assembly:Some("wall-system".into()),material:"paint".into(),triangles:panel(x,0.)}]}}
#[test]fn coordinated_architectural_edit_undo(){
 let a=SceneRevision{branch:1,topology:1,geometry:1};let b=SceneRevision{geometry:2,..a};let c=SceneRevision{geometry:3,..a};
 let (_,adapter,scene)=SurfaceMap::snapshot(a,vec![element("wall",0.),element("door",2.),element("adjacent",4.)],vec!["paint".into()]).unwrap();
 let mut service=Service::new(scene);service.configure(1,3,1,1).unwrap();service.configure(2,3,1,1).unwrap();
 let sample=|s:&plasma_render_core::world_changes::DerivedScene,i:usize,_:u32|{let x=i as f32*2.+0.25;let t=s.bvh().intersect([x,0.25,4.],[0.,0.,-1.],0.001,10.).unwrap().t;[t;3]};
 service.render_batch(1,1,sample).unwrap();service.render_batch(2,1,sample).unwrap();let original=service.image(1).unwrap();
 let pending=service.begin(1,1).unwrap();
 let updates=|z|vec![ElementUpdate{id:"wall".into(),vertices:panel(0.,z)},ElementUpdate{id:"door".into(),vertices:panel(2.,z)}];
 assert!(adapter.transaction(a,b,vec![ElementUpdate{id:"wall".into(),vertices:panel(0.,2.)},ElementUpdate{id:"missing".into(),vertices:panel(2.,2.)}]).is_err());
 assert_eq!(service.image(1).unwrap(),original);
 service.apply(adapter.transaction(a,b,updates(2.)).unwrap()).unwrap();
 assert!(service.complete(pending.ticket,&[[4.;3];3]).is_err());assert_eq!(service.image(2).unwrap().0,0);
 service.render_batch(1,1,sample).unwrap();assert_eq!(service.image(1).unwrap().1,vec![[2.;3],[2.;3],[4.;3]]);
 service.apply(adapter.transaction(b,c,updates(0.)).unwrap()).unwrap();service.render_batch(1,1,sample).unwrap();assert_eq!(service.image(1).unwrap(),original);
}
