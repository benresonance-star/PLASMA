# OIDN qualification adapter
Experimental CPU-first external CLI boundary. Requires Python NumPy and a separately installed Intel Open Image Denoise executable supporting PFM input/output and -hdr, -alb, -nrm, -o. Verify CLI version and flags before execution.
Generate matching linear radiance/albedo/normal PFM files with PRC_GUIDES and PRC_DENOISE. Generate a high-spp reference with the same scene and guide export enabled. Run:
`python tools/oidn_compare.py --prefix material --spp 16 --reference material-radiance-512spp.pfm`
Do not use tone-mapped inputs. AP1 radiance/albedo currently require explicit color-space qualification; compare in the same space. Center-ray guides may disagree with subpixel radiance at edges. External wall time includes process startup and file IO. Do not enable by default before edge, energy and material qualification.
