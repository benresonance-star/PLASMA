//! Linear HDR accumulation and conservative, feature-guided spatial filtering.
//! The filter is a preview-only derived image: never feed it back into accumulation.
use crate::scene::{dot,V};

#[derive(Clone, Copy, Default)]
pub struct Pixel {
    pub sum: V,
    pub count: u32,
    pub mean: f32,
    pub m2: f32,
    pub converged: bool,
}
impl Pixel {
    pub fn radiance(&self) -> V {
        self.sum.map(|c| c / self.count.max(1) as f32)
    }
    pub fn variance_of_mean(&self) -> f32 {
        if self.count < 2 { 0. } else {
            (self.m2 / ((self.count - 1) as f32 * self.count as f32)).max(0.)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Matte,
    Glossy,
    Emitter,
    Background,
}
#[derive(Clone, Copy)]
pub struct Guide {
    pub normal: V,
    pub albedo: V,
    pub depth: f32,
    /// Variance of the estimated mean luminance, not the individual samples.
    pub variance: f32,
    pub surface: Surface,
}
fn squared_distance(a: V, b: V) -> f32 {
    (0..3).map(|k| (a[k] - b[k]).powi(2)).sum()
}

pub fn atrous(input: &[V], guide: &[Guide], w: usize, h: usize, passes: usize)
    -> Result<Vec<V>, &'static str>
{
    if w.checked_mul(h) != Some(input.len()) || guide.len() != input.len()
        || w == 0 || h == 0 || passes > 5 {
        return Err("invalid shape");
    }
    if input.iter().flatten().any(|v| !v.is_finite())
        || guide.iter().any(|g| !g.depth.is_finite() || !g.variance.is_finite()
            || g.variance < 0. || g.normal.iter().chain(g.albedo.iter()).any(|v| !v.is_finite())) {
        return Err("nonfinite or invalid guide");
    }
    let mut a = input.to_vec();
    let mut b = a.clone();
    let kernel = [1., 4., 6., 4., 1.];
    for pass in 0..passes {
        let step = 1isize << pass;
        for y in 0..h {
            for x in 0..w {
                let i = y*w+x;
                let g = guide[i];
                // No smoothing of primary glossy, emission or sky samples.
                // This is a conservative opt-in until specular guide data is available.
                if g.surface != Surface::Matte {
                    b[i] = input[i];
                    continue;
                }
                let mut sum = [0.;3];
                let mut total = 0.;
                for dy in -2isize..=2 {
                    for dx in -2isize..=2 {
                        let xx = x as isize + dx*step;
                        let yy = y as isize + dy*step;
                        if xx < 0 || yy < 0 || xx >= w as isize || yy >= h as isize { continue; }
                        let j = yy as usize*w + xx as usize;
                        let q = guide[j];
                        if q.surface != Surface::Matte { continue; }
                        let nd = dot(g.normal,q.normal).clamp(0.,1.);
                        let ad = squared_distance(g.albedo,q.albedo);
                        let dd = (g.depth-q.depth).abs() / (0.01 + 0.02*g.depth.abs());
                        if i != j && (nd < 0.9 || ad > 0.04 || dd > 2.) { continue; }
                        // Use original HDR estimates for color weights to prevent repeated
                        // passes expanding across a shadow/highlight as the guide blurs.
                        let color = squared_distance(input[i],input[j]);
                        let nw = if i == j { 1. } else { nd.powi(32) };
                        let weight = kernel[(dx+2) as usize]*kernel[(dy+2) as usize]*nw
                            * (-ad*32. -dd -color/(0.0001+4.*(g.variance+q.variance))).exp();
                        for k in 0..3 { sum[k] += a[j][k]*weight; }
                        total += weight;
                    }
                }
                b[i] = if total > 0. { sum.map(|v| v/total) } else { a[i] };
            }
        }
        std::mem::swap(&mut a, &mut b);
    }
    Ok(a)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn matte() -> Guide {
        Guide { normal:[0.,1.,0.], albedo:[0.5;3], depth:1., variance:0.1,
            surface:Surface::Matte }
    }
    #[test] fn constant() {
        let a = vec![[0.4;3];16];
        for p in atrous(&a,&vec![matte();16],4,4,3).unwrap() {
            assert!((p[0]-0.4).abs()<1e-6);
        }
    }
    #[test] fn no_op() {
        let a = vec![[0.4;3], [2.;3]];
        assert_eq!(a,atrous(&a,&[matte();2],2,1,0).unwrap());
    }
    #[test] fn protected_surfaces_and_no_bleed() {
        for surface in [Surface::Glossy,Surface::Emitter,Surface::Background] {
            let a = vec![[0.2;3],[12.;3],[0.4;3]];
            let mut g = [matte();3];
            g[1].surface = surface;
            let out = atrous(&a,&g,3,1,3).unwrap();
            assert_eq!(out[1],a[1]);
            assert!(out[0][0]<0.41 && out[2][0]<0.41);
        }
    }
    #[test] fn hard_geometry_and_material_edges() {
        let a = [[0.2;3],[0.4;3]];
        for edge in [
            Guide{normal:[1.,0.,0.],..matte()},
            Guide{depth:10.,..matte()},
            Guide{albedo:[0.8;3],..matte()},
        ] {
            let out = atrous(&a,&[matte(),edge],2,1,3).unwrap();
            for i in 0..2 { assert!((out[i][0]-a[i][0]).abs()<1e-6); }
        }
    }
    #[test] fn reduces_checker_noise() {
        let a: Vec<V> = (0..64).map(|i|[if (i/8+i%8)%2==0 {0.4} else {0.6};3]).collect();
        let out = atrous(&a,&vec![matte();64],8,8,2).unwrap();
        let err = |a:&[V]| a.iter().map(|p|(p[0]-0.5).powi(2)).sum::<f32>();
        assert!(err(&out)<err(&a)*0.5);
    }
    #[test] fn validates_input() {
        assert!(atrous(&[[0.;3]],&[matte()],2,1,1).is_err());
        assert!(atrous(&[[f32::NAN;3]],&[matte()],1,1,1).is_err());
    }
    #[test] fn variance_of_mean() {
        let p=Pixel{sum:[6.;3],count:3,mean:2.,m2:2.,converged:false};
        assert_eq!(p.radiance(),[2.;3]);
        assert!((p.variance_of_mean()-1./3.).abs()<1e-6);
    }
}
