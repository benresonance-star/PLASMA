use plasma_render_core::{bvh::Bvh,triangle::Triangle};
#[test]#[ignore="release benchmark"]fn flat_comparison(){
 for n in [10000usize,100000,1000000]{let ts=(0..n).map(|i|{let x=(i%1000)as f32*2.;let y=(i/1000)as f32*2.;Triangle{vertices:[[x,y,0.],[x+1.,y,0.],[x,y+1.,0.]],object:i as u32,material:0}}).collect();let b=Bvh::with_binned(ts,true).unwrap();let t=std::time::Instant::now();let f=b.flat_snapshot();println!("FLAT_BUILD n={n} ms={}",t.elapsed().as_secs_f64()*1000.);
 for k in 0..6{let flat=k%2==1;let t=std::time::Instant::now();let mut hits=0;for i in 0..100000{let j=i%n;let o=[(j%1000)as f32*2.+0.2,(j/1000)as f32*2.+0.2,4.];hits+=if flat{f.occluded(o,[0.,0.,-1.],0.001,10.)}else{b.occluded(o,[0.,0.,-1.],0.001,10.)}as usize;}assert_eq!(hits,100000);println!("FLAT_PERF n={n} flat={flat} rays_per_sec={}",100000./t.elapsed().as_secs_f64());}}
}
