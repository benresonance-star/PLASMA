//! Bounded reusable CPU workers, foreground jobs preferred at dispatch.
use std::{collections::VecDeque,sync::{Arc,Mutex,Condvar,mpsc},thread};
type Task=Box<dyn FnOnce()+Send+'static>;
struct Queue{high:VecDeque<Task>,normal:VecDeque<Task>,closed:bool}
pub struct Pool{queue:Arc<(Mutex<Queue>,Condvar)>,workers:Vec<thread::JoinHandle<()>>,capacity:usize}
impl Pool{
 pub fn new(workers:usize,capacity:usize)->Self{
 assert!(workers>0&&capacity>0);
 let queue=Arc::new((Mutex::new(Queue{high:VecDeque::new(),normal:VecDeque::new(),closed:false}),Condvar::new()));
 let workers=(0..workers).map(|_|{let q=queue.clone();thread::spawn(move||loop{
 let task={let mut g=q.0.lock().unwrap();loop{if g.closed{return}if let Some(t)=g.high.pop_front().or_else(||g.normal.pop_front()){break t}g=q.1.wait(g).unwrap();}};
 let _=std::panic::catch_unwind(std::panic::AssertUnwindSafe(task));
 })}).collect();Self{queue,workers,capacity}
 }
 pub fn submit<T:Send+'static>(&self,high:bool,f:impl FnOnce()->T+Send+'static)->Result<mpsc::Receiver<T>,&'static str>{
 let (tx,rx)=mpsc::sync_channel(1);let mut q=self.queue.0.lock().unwrap();
 if q.closed||q.high.len()+q.normal.len()>=self.capacity{return Err("worker queue full")}
 let task=Box::new(move||{let _=tx.send(f());});
 if high{q.high.push_back(task)}else{q.normal.push_back(task)}self.queue.1.notify_one();Ok(rx)
 }
}
impl Drop for Pool{fn drop(&mut self){let mut q=self.queue.0.lock().unwrap();q.closed=true;q.high.clear();q.normal.clear();self.queue.1.notify_all();drop(q);for w in self.workers.drain(..){let _=w.join();}}}
#[cfg(test)]mod tests{use super::*;#[test]fn priority_and_capacity(){
 let p=Pool::new(1,2);let (tx,rx)=mpsc::channel();let (release,wait)=mpsc::channel();
 let a=p.submit(false,move||{tx.send(()).unwrap();wait.recv().unwrap()}).unwrap();rx.recv().unwrap();
 let (tx,rx)=mpsc::channel();let t=tx.clone();let b=p.submit(false,move||t.send(2).unwrap()).unwrap();let c=p.submit(true,move||tx.send(1).unwrap()).unwrap();assert!(p.submit(false,||()).is_err());release.send(()).unwrap();a.recv().unwrap();assert_eq!(rx.recv().unwrap(),1);assert_eq!(rx.recv().unwrap(),2);b.recv().unwrap();c.recv().unwrap();
}}
