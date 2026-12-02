export function compareRadiance(cpu,gpu,width,height){
 const n=width*height*3;
 if(cpu.length!==n||gpu.length!==n||n===0)throw Error("RGB buffer shape mismatch");
 let sq=0,ref=0,max=0,bias=[0,0,0];
 for(let i=0;i<n;i++){if(!Number.isFinite(cpu[i])||!Number.isFinite(gpu[i]))throw Error("Nonfinite radiance");const d=cpu[i]-gpu[i];sq+=d*d;ref+=gpu[i]*gpu[i];max=Math.max(max,Math.abs(d));bias[i%3]+=d;}
 return {width,height,rmse:Math.sqrt(sq/n),relativeRmse:Math.sqrt(sq/Math.max(ref,1e-20)),maxAbs:max,bias:bias.map(x=>x/(width*height))};
}
