"""CI-only evidence for preview filtering and exact progressive accumulation.

Reference is a separate seed stream; raw/filtered inputs are linear AP1 floats.
No image metric here constitutes qualification of glossy BRDF fidelity.
"""
import array
import hashlib
import json
import math
import os
from pathlib import Path
import subprocess
import sys
import time

root = Path(sys.argv[1] if len(sys.argv) > 1 else "preview-evidence").resolve()
root.mkdir(parents=True, exist_ok=True)
renderer = Path("target/release/render").resolve()

def render(name, size, spp, args=(), seed=0, threads=2, denoise=False, **extra):
    directory = root / name
    directory.mkdir(exist_ok=True)
    env = {**os.environ, "PRC_SIZE": str(size), "PRC_SPP": str(spp),
           "PRC_SEED_OFFSET": str(seed), "PRC_THREADS": str(threads),
           "PRC_HDR": "1", "PRC_MATERIAL_ONLY": "1", "PRC_EV": "0",
           **{k: str(v) for k, v in extra.items()}}
    start = time.perf_counter()
    subprocess.run([str(renderer), *args, *(["--denoise"] if denoise else [])],
                   cwd=directory, env=env, check=True)
    return directory, time.perf_counter()-start

def hdr(path):
    a = array.array("f")
    with path.open("rb") as f:
        a.fromfile(f, path.stat().st_size // 4)
    if sys.byteorder != "little":
        a.byteswap()
    assert all(math.isfinite(x) for x in a), path
    return a

def compare_exact(a, b):
    return all((a / name).read_bytes() == (b / name).read_bytes()
               for name in ("material.ppm", "material-linear.f32"))

fixed, _ = render("fixed", 64, 80, threads=1, args=("--mesh",))
progressive, _ = render("progressive", 64, 80, threads=2, args=("--mesh","--progressive"))
adaptive, _ = render("adaptive", 64, 96, threads=1, args=("--mesh","--adaptive"))
adaptive_pro, _ = render("adaptive-progressive", 64, 96, threads=2,
                         args=("--mesh","--adaptive","--progressive"))
def metrics(d):
    return [json.loads(row) for row in (d/"performance.jsonl").read_text().splitlines()]
def count(d):
    return sum(row["samples"] for row in metrics(d))
report = {
    "fixed_progressive_hdr_and_ppm_exact": compare_exact(fixed, progressive),
    "adaptive_progressive_hdr_and_ppm_exact": compare_exact(adaptive, adaptive_pro),
    "fixed_sample_count_exact": count(fixed) == count(progressive) == 64*64*80,
    "adaptive_sample_count_exact": count(adaptive) == count(adaptive_pro),
    "fixture_results": {},
}
fail = not all(report[k] for k in report if k != "fixture_results")
for fixture, args, extra in [
    ("cornell", ("--mesh",), {}),
    ("ribbon", ("--lab",), {"PRC_LIGHT":"strip","PRC_SPECIMEN":0,"PRC_ROUGHNESS":0.08}),
]:
    raw_dir, raw_time = render(fixture+"-16spp", 192, 16, args, **extra)
    filter_dir, filtered_time = render(fixture+"-filtered", 192, 16, args,
                                       denoise=True, **extra)
    ref_dir, ref_time = render(fixture+"-reference", 192, 384, args,
                                seed=124381317, **extra)
    raw = hdr(raw_dir/"material-linear.f32")
    filtered = hdr(filter_dir/"material-denoised-linear.f32")
    ref = hdr(ref_dir/"material-linear.f32")
    mask = (filter_dir/"material-matte-mask.u8").read_bytes()
    assert len(raw) == len(filtered) == len(ref) == 192*192*3
    assert len(mask) == len(raw)//3 and set(mask) <= {0,1}
    eligible = [i for i,v in enumerate(mask) if v]
    protected = [i for i,v in enumerate(mask) if not v]
    def rmse(img, pixels):
        return math.sqrt(sum((img[3*i+c]-ref[3*i+c])**2
                             for i in pixels for c in range(3))/(3*len(pixels)))
    max_change = max((abs(raw[3*i+c]-filtered[3*i+c])
                      for i in protected for c in range(3)), default=0.)
    r1, r2 = rmse(raw,eligible), rmse(filtered,eligible)
    result = {"raw_hdr_exact_with_denoise_enabled": compare_exact(raw_dir,filter_dir),
              "raw_hdr_sha256": hashlib.sha256((raw_dir/"material-linear.f32").read_bytes()).hexdigest(),
              "samples":16, "reference_samples":384,"reference_seed_offset":124381317,
              "filter_eligible_pixels":len(eligible), "protected_pixels":len(protected),
              "protected_max_abs_change":max_change, "raw_matte_rmse":r1,
              "filtered_matte_rmse":r2,"matte_rmse_improvement_percent":100*(r1-r2)/max(r1,1e-20),
              "raw_all_rmse":rmse(raw,range(len(mask))),
              "filtered_all_rmse":rmse(filtered,range(len(mask))),
              "raw_wall_seconds":raw_time, "filtered_wall_seconds":filtered_time,
              "reference_wall_seconds":ref_time}
    report["fixture_results"][fixture] = result
    fail |= not result["raw_hdr_exact_with_denoise_enabled"] or max_change!=0 or r2>r1
from PIL import Image
for ppm in root.glob("*/*.ppm"):
    Image.open(ppm).save(ppm.with_suffix(".png"))
(root/"qualification.json").write_text(json.dumps(report,indent=2)+"\n")
print(json.dumps(report,indent=2))
if fail:
    raise SystemExit("Preview quality or preservation gate failed; inspect artifacts.")
