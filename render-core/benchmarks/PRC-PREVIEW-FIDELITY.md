# PRC — progressive preview fidelity gate

Status: implementation candidate; CI evidence required before qualification.

## Contract

- Fixed-sample transport, path seeds and raw final PPM are unchanged at the default seed.
- Progressive fixed sampling retains the original linear AP1 sum, count and Welford luminance moments. It traces only new samples. The last pass must be bit-identical to a single fixed run, independent of worker count.
- Adaptive convergence is sticky across checkpoints within a render; restarting a converged pixel at the next checkpoint would change the sample set and defeat the budget.
- `--denoise` creates a separate final preview on explicit request. It never replaces raw HDR, raw PPM or the accumulated state. `PRC_HDR=1` emits additional filtered linear HDR and a byte mask (1 = eligible matte, 0 = excluded).
- Filter only matte primary hits, rejecting geometry/material discontinuities with normal, depth and albedo guides. Direct emitter, primary coated ribbon, and misses remain bit-identical to raw. Center-ray guides cannot perfectly segment mixed subpixel samples; reflected illumination on matte surfaces is not separately classified. This filter is deliberately not a specular, temporal, neural or final-quality denoiser.
- Report render time and wall time separately. Ray-query counts exclude denoiser guide rays. The optional filter does not imply a transport speedup.
- `PRC_SEED_OFFSET` defaults to zero. Independent seed stream for reference prevents comparing a filter against an identical sample sequence.

## Evidence

Run `cargo test && cargo build --release --bin render && python web/qualify_preview.py` from rust-core (Pillow for PNG outputs).
The PRC preview fidelity qualification workflow runs exact 80-spp fixed and 96-spp adaptive HDR/PPM parity across one/two workers and reuses sample counts as a separate check. A 16-spp raw/filtered pair is compared in linear HDR to an independently seeded 384-spp reference for Cornell and coated-ribbon strip fixtures. Gate requires identical raw files with filtering toggled, zero change on protected pixels, and no worsening of eligible-matte RMSE on either fixture. Artifacts include raw, filtered, reference, masks, and performance logs. Passing RMSE is not proof of visual quality; inspect silhouettes, contacts, cast shadows and strip highlights.

## Follow-up

Use the evidence to choose whether to retain the filter. Next: sample-aware geometry guides, separate diffuse/specular transport buffers, normal/roughness/reflection-distance guides, then temporal reprojection with explicit disocclusion/revision rejection. GPU/RTX and actual viewport integration remain separate validation gates. Never approve main integration or silently replace final-quality transport with preview output.
