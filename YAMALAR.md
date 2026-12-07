# Laptop performance experiments on top of larp v1.2.3

Unofficial branch. Tested on an RTX 4060 Laptop (8 GB) + i7-13700H, Series S mode.
Every switch below is **off** unless its environment variable is set
(with the bundled launchers, add it in `Larp\bin\launch.ps1` after the cleanup block).

## Performance experiments

| Variable | What it does |
|---|---|
| `LARP_HEAP_DOGRUDAN=1` | Graphics descriptor heap in card memory, written directly by the CPU (no staging copy) |
| `LARP_NESNE_DOGRUDAN=1` | Uploaded objects in card memory, written directly by the CPU (no copy) |
| `LARP_DOKU_ONCEDEN=1` | Texture mips are prepared ahead in the background |
| `LARP_DOKU_IS=<n>` | Number of texture worker threads (we use 4) |
| `LARP_KOPYA_ATLA=kare` | Skips repeated per-frame copies |
| `LARP_KOPYA_PARALEL=<n>` | Records large copy sends on several threads |
| `LARP_RB_KARE=1` | Readback copies once per frame |
| `LARP_PARCA_HIZLI=1` | Block-indexed geometry piece lookup (measured: no gain) |
| `LARP_GUC_TAM=1` | Turns off Windows power throttling (EcoQoS) for the process |
| `LARP_DS_ONCELIK` | DirectStorage worker thread priority |
| `LARP_DRIVER_CACHE_TRIM` | Driver cache trimming |

## Shader translation (changing these recompiles all shaders)

| Variable | What it does |
|---|---|
| `LARP_VEC_LOAD=1` | Constant buffer reads in groups of 4 |
| `LARP_HIZLI_CARPMA=1` | Legacy (DX9-style) multiply translated as a normal multiply |
| `LARP_HIZLI_BOLME`, `LARP_HIZLI_F16`, `LARP_HIZLI_MINMAX`, `LARP_KISKAC_YOK`, `LARP_KAYDIRMA_YOK` | Simpler translations for division, f16, min/max, clamps and shifts |
| `LARP_SHADER_OPT`, `LARP_SHADER_LOOP_LIMIT`, `LARP_MESH_EDGE_FLAGS` | Translator experiments |

## Measurement only

- `LARP_HAZIRLIK_SAY=1`: per-frame CPU preparation timings in the log
- `LARP_EI_BOS`, `LARPYAMA_BG=allow`: diagnostics

## Results (honest)

- Heavy city: about 19-21 fps; the frame is bound by the CPU (the title's own thread chain plus per-draw translation), not the GPU.
- Light areas and story sections: 30+ fps.
- Several switches were measured with no gain. The CPU clock on this laptop is limited by heat (about 89 C), not by power settings.
- The commit message of `4aaeeb5` names `LARP_TOPLU2` and `LARP_KEPT_MIPS_MB`: those are not variables of this branch
  (`TOPLU2` is our launcher's name for the shader group above; `LARP_KEPT_MIPS_MB` is upstream's own).
