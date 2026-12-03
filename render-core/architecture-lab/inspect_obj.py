"""Read-only OBJ inspection; does not infer units or alter source."""
import argparse, hashlib, json, math
from pathlib import Path
def inspect(path):
    lo=[math.inf]*3; hi=[-math.inf]*3
    vertices=faces=triangles=normals=uvs=invalid=0
    materials=set(); libraries=set(); digest=hashlib.sha256()
    with open(path,'rb') as f:
        for raw in f:
            digest.update(raw)
            parts=raw.split(b'#',1)[0].split()
            if not parts: continue
            kind,*args=parts
            if kind==b'v':
                vertices+=1
                try:
                    xyz=list(map(float,args[:3]))
                    if len(xyz)!=3 or not all(map(math.isfinite,xyz)): raise ValueError()
                    for i,x in enumerate(xyz): lo[i]=min(lo[i],x); hi[i]=max(hi[i],x)
                except ValueError: invalid+=1
            elif kind==b'f':
                faces+=1; triangles+=max(0,len(args)-2)
                if len(args)<3: invalid+=1
                for token in args:
                    try:
                        idx=int(token.split(b'/')[0])
                        if idx==0 or idx< -vertices: invalid+=1
                    except ValueError: invalid+=1
            elif kind==b'vn': normals+=1
            elif kind==b'vt': uvs+=1
            elif kind==b'usemtl': materials.add(b' '.join(args).decode(errors='replace'))
            elif kind==b'mtllib': libraries.add(b' '.join(args).decode(errors='replace'))
    finite=all(map(math.isfinite,lo+hi))
    return dict(file=Path(path).name,bytes=Path(path).stat().st_size,sha256=digest.hexdigest(),vertices=vertices,faces=faces,estimated_triangles=triangles,normals=normals,uvs=uvs,invalid_records=invalid,bounds=[lo,hi] if finite else None,extent=[b-a for a,b in zip(lo,hi)] if finite else None,materials=sorted(materials),material_libraries=sorted(libraries),units=None,axis=None,limitations="Polygon fan count estimate only; positive forward indices, topology, coverage, units and orientation require independent validation.")
if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('obj');p.add_argument('--output',default='mesh-audit.json');a=p.parse_args()
    result=inspect(a.obj);Path(a.output).write_text(json.dumps(result,indent=2,allow_nan=False));print(json.dumps(result,indent=2))
