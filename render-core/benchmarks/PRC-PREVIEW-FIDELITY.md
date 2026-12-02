# PRC — progressive preview fidelity gate

Status: CPU preview fidelity gate passed on source commit `0529d69d4edb6814378377b6dec9828c7c548570`. Full render-core integration and GPU/viewport qualification remain open.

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

## Recorded evidence — 0529d69

- [Successful preview-fidelity workflow](https://github.com/benresonance-star/PLASMA/actions/runs/46982865528) and [render evidence artifact](https://github.com/benresonance-star/PLASMA/actions/runs/46982865528/artifacts/15660662721).
- Native tests and release build passed in the same workflow. Fixed and adaptive progressive HDR and PPM matched their one-shot counterparts byte-for-byte despite varying worker count. Fixed total = 327,680 samples / 2,486,121 ray queries; adaptive total = 340,288 samples / 2,589,128 ray queries for both execution modes.
- 192 × 192, 16 spp against independently offset 384 spp reference, two workers:

| Scene | Raw matte RMSE | Filtered matte RMSE | Reduction | Protected primary pixels | Maximum protected change |
|---|---:|---:|---:|---:|---:|
| Cornell | 0.076088 | 0.053793 | 29.30% | 779 | 0 |
| Ribbon | 0.035515 | 0.015682 | 55.84% | 3,037 | 0 |

Raw HDR and PPM matched with filtering enabled/disabled in both scenes. End-to-end paired timings: Cornell 0.626 s raw / 0.663 s filtered; ribbon 0.611 s raw / 0.650 s filtered. These are wall times on small fixtures, not isolated filter overhead or a general render speedup.

Visual inspection: substantial diffuse noise suppression; shape, visible contact shadows and ceiling emitter preserved. Glossy ribbon retains visible noise by design; the existing controlled strip reflection is still not strongly defined even in the reference. Low-roughness optical qualification remains open. Center-ray class masks are not a guarantee of all mixed-subpixel or indirect specular fidelity.
