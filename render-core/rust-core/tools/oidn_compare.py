"""External OIDN CLI adapter. Inputs are linear HDR PFM, never display RGB."""
import argparse, pathlib, subprocess, numpy as np, json, time

def read_pfm(path):
    with open(path,'rb') as f:
        assert f.readline().strip()==b'PF'
        w,h=map(int,f.readline().split())
        scale=float(f.readline())
        assert scale!=0
        a=np.frombuffer(f.read(),dtype='<f4' if scale<0 else '>f4')
        assert a.size==w*h*3
        a=a.reshape(h,w,3)[::-1]*abs(scale)
        assert np.isfinite(a).all()
        return a

def main():
    p=argparse.ArgumentParser()
    p.add_argument('--exe',default='oidnDenoise')
    p.add_argument('--prefix',required=True)
    p.add_argument('--spp',type=int,required=True)
    p.add_argument('--reference',required=True)
    a=p.parse_args()
    paths={k:pathlib.Path(f'{a.prefix}-{k}-{a.spp}spp.pfm') for k in ('radiance','albedo','normal')}
    raw=read_pfm(paths['radiance'])
    ref=read_pfm(a.reference)
    assert raw.shape==ref.shape
    for k in ('albedo','normal'):
        assert read_pfm(paths[k]).shape==raw.shape
    out=pathlib.Path(f'{a.prefix}-oidn-{a.spp}spp.pfm')
    start=time.perf_counter()
    subprocess.run([a.exe,'-hdr',str(paths['radiance']),'-alb',str(paths['albedo']),'-nrm',str(paths['normal']),'-o',str(out)],check=True)
    elapsed=time.perf_counter()-start
    filtered=read_pfm(out)
    assert filtered.shape==raw.shape
    def metrics(x):
        d=x-ref
        return {'rmse':float(np.sqrt(np.mean(d*d))), 'bias':float(np.mean(d))}
    report={'raw':metrics(raw),'oidn':metrics(filtered),'external_wall_seconds':elapsed,'spp':a.spp}
    out.with_suffix('.json').write_text(json.dumps(report,indent=2))
    print(json.dumps(report))
if __name__=='__main__': main()
