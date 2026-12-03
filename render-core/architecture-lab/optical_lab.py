"""Generate paired neutral architectural scenes with stable triangle ordering."""
import sys
from pathlib import Path
def scene(opened):
    lines=[]
    n=0
    def quad(a,b,c,d):
        nonlocal n
        for p in (a,b,c,d): lines.append("v "+" ".join(map(str,p)))
        lines.extend([f"f {n+1} {n+2} {n+3}",f"f {n+1} {n+3} {n+4}"])
        n+=4
    quad((-4,0,-3),(4,0,-3),(4,0,3),(-4,0,3))
    quad((-4,3,-3),(-4,3,3),(4,3,3),(4,3,-3))
    quad((-4,0,-3),(-4,3,-3),(4,3,-3),(4,0,-3))
    quad((4,0,-3),(4,3,-3),(4,3,3),(4,0,3))
    quad((-4,0,3),(4,0,3),(4,3,3),(-4,3,3))
    # Left exterior wall omitted to admit sky; right room enclosed.
    quad((0,0,-3),(0,3,-3),(0,3,-0.8),(0,0,-0.8))
    quad((0,0,0.8),(0,3,0.8),(0,3,3),(0,0,3))
    quad((0,2.2,-0.8),(0,3,-0.8),(0,3,0.8),(0,2.2,0.8))
    # Sliding door moves against partition, retaining vertex order.
    z=1.7 if opened else 0
    quad((0.02,0,-0.8+z),(0.02,2.2,-0.8+z),(0.02,2.2,0.8+z),(0.02,0,0.8+z))
    return "\n".join(lines)+"\n"
out=Path(sys.argv[1]);out.mkdir(parents=True,exist_ok=True)
for state in ("closed","open"): (out/f"{state}.obj").write_text(scene(state=="open"))
