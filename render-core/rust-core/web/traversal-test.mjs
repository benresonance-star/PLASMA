export async function testTraversal(){
 const adapter=await navigator.gpu?.requestAdapter();if(!adapter)return {status:"unsupported"};
 const device=await adapter.requestDevice();const buffers=[];
 try{
 const response=await fetch("./traversal.wgsl");if(!response.ok)throw Error("shader HTTP "+response.status);
 const module=device.createShaderModule({code:await response.text()});
 const info=await module.getCompilationInfo();if(info.messages.some(m=>m.type==="error"))throw Error(info.messages.map(m=>m.message).join("\n"));
 const pipeline=await device.createComputePipelineAsync({layout:"auto",compute:{module,entryPoint:"main"}});
 const tri=new Float32Array(32);tri.set([0,0,0,0,1,0,0,0,0,1,0,0],0);tri.set([0,0,-1,0,1,0,-1,0,0,1,-1,0],16);
 const node=new ArrayBuffer(144),nv=new DataView(node);
 function setNode(i,min,max,links){const b=i*48;min.forEach((v,j)=>nv.setFloat32(b+j*4,v,true));max.forEach((v,j)=>nv.setFloat32(b+16+j*4,v,true));links.forEach((v,j)=>nv.setUint32(b+32+j*4,v,true));}
 setNode(0,[0,0,-1],[1,1,0],[1,2,0,0]);setNode(1,[0,0,-1],[1,1,-1],[0,0,0,1]);setNode(2,[0,0,0],[1,1,0],[0,0,1,1]);
 const indices=new Uint32Array([1,0]),N=4096,rays=new Float32Array(N*8),expected=[];
 for(let i=0;i<N;i++){const x=Math.fround(((i%64)+.25)/48),y=Math.fround((Math.floor(i/64)+.25)/48),limit=i%7===0?.5:4; rays.set([x,y,1,0,0,0,-1,limit],i*8);expected.push(x+y<=1&&limit>=1?0:0xffffffff);}
 function buffer(data,usage){const b=device.createBuffer({size:data.byteLength,usage:usage|GPUBufferUsage.COPY_DST});buffers.push(b);device.queue.writeBuffer(b,0,data);return b;}
 const inputs=[tri,node,indices,rays].map(a=>buffer(a,GPUBufferUsage.STORAGE));
 const output=device.createBuffer({size:N*16,usage:GPUBufferUsage.STORAGE|GPUBufferUsage.COPY_SRC});buffers.push(output);
 const read=device.createBuffer({size:N*16,usage:GPUBufferUsage.COPY_DST|GPUBufferUsage.MAP_READ});buffers.push(read);
 const group=device.createBindGroup({layout:pipeline.getBindGroupLayout(0),entries:[...inputs,output].map((buffer,binding)=>({binding,resource:{buffer}}))});
 const start=performance.now(),encoder=device.createCommandEncoder(),pass=encoder.beginComputePass();pass.setPipeline(pipeline);pass.setBindGroup(0,group);pass.dispatchWorkgroups(Math.ceil(N/64));pass.end();encoder.copyBufferToBuffer(output,0,read,0,N*16);device.queue.submit([encoder.finish()]);await read.mapAsync(GPUMapMode.READ);
 const elapsed=performance.now()-start,v=new DataView(read.getMappedRange());let mismatches=0,maxError=0;
 for(let i=0;i<N;i++){const off=i*16,id=v.getUint32(off+12,true);if(id!==expected[i]){mismatches++;continue;}if(id===0){const err=Math.max(Math.abs(v.getFloat32(off,true)-1),Math.abs(v.getFloat32(off+4,true)-rays[i*8]),Math.abs(v.getFloat32(off+8,true)-rays[i*8+1]));maxError=Math.max(maxError,err);if(!Number.isFinite(err)||err>1e-5)mismatches++;}}
 read.unmap();return {status:mismatches?"failed":"passed",rays:N,mismatches,maxError,dispatchAndReadbackMs:elapsed,adapter:adapter.info?.description||"undisclosed"};
 }finally{for(const b of buffers)b.destroy();device.destroy();}
}
