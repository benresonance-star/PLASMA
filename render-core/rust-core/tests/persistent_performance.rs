//! Explicit release-mode performance probe; no timing assertions on shared CI.
use plasma_render_core::{bvh::Bvh,triangle::Triangle,persistent::Service,world_changes::{DerivedScene,SceneRevision,ChangeSet,VertexEdit}};
use std::{time::Instant,sync::{mpsc,Mutex}};
#[test]
#[ignore="run explicitly in release mode"]
fn persistent_performance(){
 for n in [10000usize,100000,1000000]{
 let ts:Vec<_>=(0..n).map(|i|{let x=(i%1000) as f32*2.;let y=(i/1000) as f32*2.;Triangle{vertices:[[x,y,0.],[x+1.,y,0.],[x,y+1.,0.]],object:i as u32,material:0}}).collect();
 let v=ts[n/2].vertices;let a=SceneRevision{branch:1,topology:1,geometry:1};
 let t=Instant::now();let tree=Bvh::with_binned(ts,true).unwrap();let build=t.elapsed();
 let mut s=Service::new(DerivedScene::new(tree,a));s.configure(1,32,32,1).unwrap();
 let mut rev=a;let mut times=Vec::new();
 for k in 0..100{let next=SceneRevision{geometry:rev.geometry+1,..rev};let t=Instant::now();s.apply(ChangeSet{base:rev,next,edits:vec![VertexEdit{object:(n/2) as u32,triangle:n/2,vertices:v.map(|p|[p[0],p[1],(k%2) as f32])}]}).unwrap();times.push(t.elapsed().as_secs_f64()*1000.);rev=next;}
 times.sort_by(f64::total_cmp);
 let (started,rx)=mpsc::channel();let (release,wait)=mpsc::channel();let wait=Mutex::new(wait);
 let job=s.launch(1,1,move|_,i,_|{if i==0{started.send(()).unwrap();wait.lock().unwrap().recv().unwrap();}[1.;3]}).unwrap();rx.recv().unwrap();
 let next=SceneRevision{geometry:rev.geometry+1,..rev};let t=Instant::now();s.apply(ChangeSet{base:rev,next,edits:vec![VertexEdit{object:(n/2) as u32,triangle:n/2,vertices:v}]}).unwrap();let concurrent=t.elapsed();let t=Instant::now();release.send(()).unwrap();assert!(s.finish_job(job).is_err());let cancel=t.elapsed();
 let t=Instant::now();let mut hits=0;for i in 0..100000{let j=i%n;let x=(j%1000) as f32*2.+0.2;let y=(j/1000) as f32*2.+0.2;hits+=s.scene().bvh().occluded([x,y,4.],[0.,0.,-1.],0.001,10.) as usize;}let rays=t.elapsed();assert_eq!(hits,100000);
 println!("PERF n={} build_ms={:.3} edit_p50_ms={:.6} edit_p95_ms={:.6} concurrent_edit_ms={:.6} cancel_after_release_ms={:.6} rays_per_sec={:.0}",n,build.as_secs_f64()*1000.,times[50],times[95],concurrent.as_secs_f64()*1000.,cancel.as_secs_f64()*1000.,100000./rays.as_secs_f64());
 }
}
