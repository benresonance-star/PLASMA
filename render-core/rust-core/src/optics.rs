//! Optical interface kernels; not yet a complete layered BSDF.
pub fn fresnel(cos_i:f32,eta_i:f32,eta_t:f32)->f32{
 let c=cos_i.abs().clamp(0.,1.);
 let sin_t2=(eta_i/eta_t).powi(2)*(1.-c*c);
 if sin_t2>=1.{return 1.}
 let t=(1.-sin_t2).sqrt();
 let rs=(eta_i*c-eta_t*t)/(eta_i*c+eta_t*t);
 let rp=(eta_t*c-eta_i*t)/(eta_t*c+eta_i*t);
 0.5*(rs*rs+rp*rp)
}
pub fn beer(absorption:[f32;3],distance:f32)->[f32;3]{absorption.map(|a|(-a.max(0.)*distance.max(0.)).exp())}
pub fn coat_base_weight(ci:f32,co:f32,ior:f32,thickness:f32,absorption:[f32;3])->[f32;3]{
 let ior=ior.max(1.0001);
 let ct=|c:f32|(1.-(1.-c.abs().clamp(0.,1.).powi(2))/ior.powi(2)).sqrt();
 let path=thickness.max(0.)*(1./ct(ci).max(1e-6)+1./ct(co).max(1e-6));
 let f=(1.-fresnel(ci,1.,ior))*(1.-fresnel(co,1.,ior));
 beer(absorption,path).map(|x|x*f)
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn normal(){assert!((fresnel(1.,1.,1.5)-0.04).abs()<1e-6);}
 #[test]fn tir(){assert_eq!(fresnel(0.5,1.5,1.),1.);}
 #[test]fn grazing(){assert!((fresnel(0.,1.,1.5)-1.).abs()<1e-6);}
 #[test]fn coat(){let w=coat_base_weight(1.,1.,1.5,0.,[0.;3]);assert!((w[0]-0.9216).abs()<1e-6);}
 #[test]fn absorption(){let a=beer([0.,1.,2.],1.);assert!(a[0]>a[1]&&a[1]>a[2]);}
}
