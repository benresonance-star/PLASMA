//! Conservative derived rendering invalidation. Revision IDs must be immutable and branch-safe.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Revision{pub geometry:u64,pub topology:u64,pub materials:u64,pub lighting:u64,pub camera:u64,pub integrator:u64,pub display:u64,pub branch:u64}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum GeometryUpdate{Reuse,RefitCandidate,Rebuild}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Invalidation{pub geometry:GeometryUpdate,pub reset_accumulation:bool,pub invalidate_radiance_cache:bool,pub redraw:bool}
pub fn classify(old:Revision,new:Revision)->Invalidation{
 let branch=old.branch!=new.branch;
 let topology=old.topology!=new.topology;
 let geom=old.geometry!=new.geometry;
 let optical=branch||topology||geom||old.materials!=new.materials||old.lighting!=new.lighting||old.integrator!=new.integrator;
 let reset=optical||old.camera!=new.camera;
 Invalidation{geometry:if branch||topology{GeometryUpdate::Rebuild}else if geom{GeometryUpdate::RefitCandidate}else{GeometryUpdate::Reuse},reset_accumulation:reset,invalidate_radiance_cache:optical,redraw:reset||old.display!=new.display}
}
#[cfg(test)]mod tests{
 use super::*;
 fn base()->Revision{Revision{geometry:1,topology:1,materials:1,lighting:1,camera:1,integrator:1,display:1,branch:1}}
 #[test]fn local_edit_global_optics(){let a=base();let b=Revision{geometry:2,..a};let p=classify(a,b);assert_eq!(p.geometry,GeometryUpdate::RefitCandidate);assert!(p.reset_accumulation&&p.invalidate_radiance_cache);}
 #[test]fn display_only(){let a=base();let p=classify(a,Revision{display:2,..a});assert_eq!(p.geometry,GeometryUpdate::Reuse);assert!(!p.reset_accumulation&&!p.invalidate_radiance_cache&&p.redraw);}
 #[test]fn camera_reuses_world_cache(){let a=base();let p=classify(a,Revision{camera:2,..a});assert!(p.reset_accumulation&&!p.invalidate_radiance_cache);}
 #[test]fn branch_isolation(){let a=base();let p=classify(a,Revision{branch:2,..a});assert_eq!(p.geometry,GeometryUpdate::Rebuild);assert!(p.reset_accumulation&&p.invalidate_radiance_cache);}
}
