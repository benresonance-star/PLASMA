"""Compare matched linear HDR buffers; reference convergence is reported, not assumed."""
import json,sys
from pathlib import Path
import numpy as np
root=Path(sys.argv[1])
def load(p):
    a=np.fromfile(p,dtype='<f4').reshape(192,256,3).astype(np.float64)
    assert np.isfinite(a).all(),p
    return a
def metrics(a,b):
    w=np.array([.2722287,.6740818,.0536895])
    x,y=a@w,b@w
    scale=max(float(np.sqrt(np.mean(b*b))),1e-12)
    regions=[]
    for i in range(0,192,32):
        for j in range(0,256,32):
            u,v=x[i:i+32,j:j+32],y[i:i+32,j:j+32]
            regions.append(float(abs(u.mean()-v.mean())/max(abs(v.mean()),.001)))
    return dict(relative_hdr_rmse=float(np.sqrt(np.mean((a-b)**2))/scale),
        luminance_bias=float((x.mean()-y.mean())/max(abs(y.mean()),1e-12)),
        regional_relative_error_p95=float(np.percentile(regions,95)),
        gradient_rmse=float(np.sqrt(np.mean((np.diff(x,axis=1)-np.diff(y,axis=1))**2)+np.mean((np.diff(x,axis=0)-np.diff(y,axis=0))**2))))
out={}
for state in ('closed','open','undo'):
    paths=sorted((root/'reference').glob(f'reference-{state}-*spp.hdrbin'),key=lambda p:int(p.stem.split('-')[-1][:-3]))
    assert len(paths)==2,paths
    first=load(paths[-1])
    independent=sorted((root/'reference-independent').glob(f'reference-{state}-*spp.hdrbin'),key=lambda p:int(p.stem.split('-')[-1][:-3]))
    assert len(independent)==2,independent
    assert independent[-1].name==paths[-1].name
    second=load(independent[-1])
    ref=(first+second)*0.5
    assert not np.array_equal(first,second), "independent seed did not change output"
    out[state]={'reference_checkpoints':[p.name for p in paths],'convergence':metrics(load(paths[0]),first),'independent_convergence':metrics(load(independent[0]),second),'independent_difference':metrics(first,second),'reference_uncertainty_estimate':metrics(first,ref),'reference_samples':2*int(paths[-1].stem.split('-')[-1][:-3]),'candidates':{}}
    for p in sorted((root/'viewport').glob(f'viewport-{state}-*.hdrbin')):
        out[state]['candidates'][p.name]=metrics(load(p),ref)
    assert len(out[state]['candidates'])==6
    out[state]['portal_candidates']={}
    for p in sorted((root/'portal').glob(f'viewport-{state}-*.hdrbin')):
        out[state]['portal_candidates'][p.name]=metrics(load(p),ref)
    assert len(out[state]['portal_candidates'])==6
    out[state]['guided_candidates']={p.name:metrics(load(p),ref) for p in sorted((root/'guided').glob(f'viewport-{state}-*.hdrbin'))}
    assert len(out[state]['guided_candidates'])==6
    out[state]['adaptive_guided_candidates']={p.name:metrics(load(p),ref) for p in sorted((root/'adaptive-guided').glob(f'viewport-{state}-*.hdrbin'))}
    assert len(out[state]['adaptive_guided_candidates'])==6
    a=out[state]['candidates'][f'viewport-{state}-17spp-raw.hdrbin']['relative_hdr_rmse']
    b=out[state]['portal_candidates'][f'viewport-{state}-17spp-raw.hdrbin']['relative_hdr_rmse']
    out[state]['portal_relative_error_reduction']=1-b/max(a,1e-12)
for folder in ('reference','reference-independent'):
    assert np.array_equal(load(root/folder/'reference-closed-1024spp.hdrbin'),load(root/folder/'reference-undo-1024spp.hdrbin')),folder
(root/'fidelity.json').write_text(json.dumps(out,indent=2))
