export async function qualify(url="./plasma_render_core.wasm"){
 const result={secureContext:globalThis.isSecureContext===true,wasm:false,webgpu:false,checks:[],errors:[],renderer:"existing"};
 try{
 const response=await fetch(url);if(!response.ok)throw Error("WASM HTTP "+response.status);
 const {instance}=await WebAssembly.instantiate(await response.arrayBuffer(),{});
 const e=instance.exports;
 const check=(name,ok)=>result.checks.push({name,ok});
 check("ABI",e.prc_abi_version()===1);
 let seed=(Math.imul(17,747796405)+2891336453)>>>0;
 let w=Math.imul((seed>>>((seed>>>28)+4))^seed,277803737)>>>0;
 check("RNG",e.prc_rng(17)===(((w>>>22)^w)>>>8)/16777216);
 check("MIS",Math.abs(e.prc_mis(2,3)-4/13)<1e-6);
 check("GGX",Math.abs(e.prc_ggx(0)-.32**4/Math.PI)<1e-6);
 check("white glazing",e.prc_white_material(3,0,2)===3&&e.prc_white_material(3,0,1)===0);
 result.wasm=result.checks.every(c=>c.ok);
 }catch(e){result.errors.push(String(e));}
 try{const adapter=await globalThis.navigator?.gpu?.requestAdapter();result.webgpu=!!adapter;}catch(e){result.errors.push(String(e));}
 // Qualification only. Do not switch to an incomplete CPU renderer.
 return result;
}
