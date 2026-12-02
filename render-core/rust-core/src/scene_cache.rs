//! Single-entry persistent derived scene cache. Keys must identify immutable geometry revisions.
pub struct SceneCache<K,T>{entry:Option<(K,T)>}
impl<K:Eq,T> SceneCache<K,T>{
 pub fn new()->Self{Self{entry:None}}
 pub fn get_or_build<E>(&mut self,key:K,build:impl FnOnce()->Result<T,E>)->Result<&T,E>{
 if self.entry.as_ref().map_or(true,|(k,_)|k!=&key){let value=build()?;self.entry=Some((key,value));}
 Ok(&self.entry.as_ref().unwrap().1)
 }
 pub fn clear(&mut self){self.entry=None;}
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn reuse_and_replace(){let mut c=SceneCache::new();assert_eq!(*c.get_or_build(1,||Ok::<_,()>(42)).unwrap(),42);assert_eq!(*c.get_or_build(1,||->Result<i32,()>{panic!("unexpected rebuild")}).unwrap(),42);assert!(c.get_or_build(2,||Err(())).is_err());assert_eq!(*c.get_or_build(1,||->Result<i32,()>{panic!("lost previous scene")}).unwrap(),42);assert_eq!(*c.get_or_build(2,||Ok::<_,()>(43)).unwrap(),43);}
}
