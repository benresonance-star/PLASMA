// R05G.01 experimental CPU material contract; linear RGB, metres.
export const version="plasma.material.v1";
const unit=(x)=>Number.isFinite(x)&&x>=0&&x<=1;
const clamp=x=>Math.max(0,Math.min(1,x));
export function validate(m){
 const errors=[];
 for(const k of ["roughness","metalness","coatWeight","coatRoughness","transmission","sheen"])if(!unit(m[k]))errors.push(k);
 for(const k of ["ior","coatIOR"])if(!Number.isFinite(m[k])||m[k]<1)errors.push(k);
 for(const k of ["thickness","filmThicknessNm","apertureRadius"])if(!Number.isFinite(m[k])||m[k]<0)errors.push(k);
 for(const k of ["baseColor","absorption","emission"])if(!Array.isArray(m[k])||m[k].length!==3||m[k].some(x=>!Number.isFinite(x)||x<0||(k==="baseColor"&&x>1)))errors.push(k);
 if(typeof m.thinWalled!=="boolean")errors.push("thinWalled");
 return errors;
}
export function material(overrides={}){const m={version,baseColor:[.5,.5,.5],roughness:.4,metalness:0,ior:1.5,coatWeight:0,coatRoughness:.1,coatIOR:1.5,transmission:0,sheen:0,thickness:.001,filmThicknessNm:0,apertureRadius:0,absorption:[0,0,0],emission:[0,0,0],thinWalled:false,...overrides};const e=validate(m);if(e.length)throw Error(e.join(","));return m;}
export function fresnel(c,ni=1,nt=1.5){c=clamp(c);const st2=(ni/nt)**2*(1-c*c);if(st2>=1)return 1;const t=Math.sqrt(1-st2);if(ni===nt)return 0;return .5*(((ni*c-nt*t)/(ni*c+nt*t))**2+((nt*c-ni*t)/(nt*c+ni*t))**2);}
export function beer(absorption,distance){return absorption.map(a=>Math.exp(-a*Math.max(0,distance)));}
export function exposure({accessibility=1,upward=0,rain=0,drainage=0,adhesion=.5,source=1}={}){
 for(const x of [accessibility,upward,rain,drainage,adhesion,source])if(!unit(x))throw Error("exposure range");
 const shelter=1-accessibility;
 const deposition=source*adhesion*(.55*upward+.45*shelter);
 const wash=rain*drainage*accessibility;
 return {shelter,deposition,wash,dirtPotential:clamp(deposition*(1-wash))};
}
// AO accessibility is cosine-weighted unoccluded hemisphere fraction.
// Never multiply photographic path-traced radiance by this value.
export function accessibility(samples){if(!samples.length||samples.some(x=>typeof x!=="boolean"))throw Error("boolean cosine-weighted visibility samples required");return samples.filter(Boolean).length/samples.length;}
export function selfTest(){let count=0;const check=(x)=>{if(!x)throw Error("test "+count);count++};check(Math.abs(fresnel(1)-.04)<1e-12);check(fresnel(.1,1.5,1)===1);check(fresnel(.5,1,1)===0);check(accessibility([true,false,true,false])===.5);check(exposure({accessibility:0}).dirtPotential>exposure({accessibility:1}).dirtPotential);check(exposure({upward:1,rain:1,drainage:1}).dirtPotential===0);for(let i=0;i<=100;i++){const f=fresnel(i/100);check(f>=0&&f<=1);check(beer([1,2,3],i/100).every(x=>x>=0&&x<=1));}check(validate(material()).length===0);return count;}
