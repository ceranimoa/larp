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

## Added 7 Dec (second update)

### Ported from the GIMZZY larp build 3.0.0 (GPL-3.0)

These parts come from GIMZZY's larp build ("Modifications Copyright (C) 2026 GIMZZY",
GPL-3.0-or-later, the same license as larp). Only parts that do not need Streamline were taken.
All are off unless set.

| Variable | What it does |
|---|---|
| `LARP_RECSET_GUARD=1` | Guard against the title's 16-bit record-set overflow (a known crash) |
| `LARP_VIEW_FINISH_GUARD=1` | Bounds the title's view-finish lookup so it cannot spin forever (watchdog kill) |
| `LARP_HOOK_CATCH=1` | A panic in a hook body is caught and logged; the title's own behaviour runs instead |
| `LARP_DENORMALS=keep` | Title threads flush denormal floats to zero like the console (on by default; `keep` turns it off) |
| `LARP_RECORD_SIDE=report` | Reports the priority/cores of the title's recording threads (`LARP_RECORD_SIDE_*` tune it) |
| `LARP_INTERP_HIGH_HALF=1` | Shader fix: 16-bit pixel interpolation into the high half of a register (smoke/fire drawn as solid rectangles without it) |
| `LARP_MESH_EXACT=1` | Mesh programs report their own vertex/primitive counts instead of the declared maxima |
| (always) | Water tile shader (`TV_GenerateTiles`) code patch by hash |

The two shader switches change the shader cache key: the first launch translates every shader again.

### Our own

| Variable | What it does |
|---|---|
| `LARP_PAD_KENAR=1` | Short button presses/releases (and trigger taps) between two input reads of the title are served in order instead of being lost: fire-button spam registers every press. Nothing older than 100 ms is replayed. |
| `LARP_LOD_YENIDEN=1` | The title takes `lod_scale` only from a change, not from the settings block at start: the file's value was put in, but the game ran at its own 1 until the value was changed in F10 and back. Once the world is up (>= 1500 draws per frame for 6 s), the title's value and then the file's value are given once, the menu's way (the file is not written). `=lod_scale,grass_lod` names other keys. Not tried in game yet. |
| `LARP_HEAP_KILITSIZ=1` | With `LARP_HEAP_DOGRUDAN`, descriptor bytes are written to the card without the feed's single lock |
| `LARP_AYAR_KOMUT=1` | Test only: `ayar_komut.txt` next to the settings is applied live like an F10 menu change |
| `LARP_TAVAN_DOSYA=<path>` | Test only (breaks the image on purpose): drops chosen barrier classes to measure their cost |

### Result

One 4-minute session with the GIMZZY guards on and LOD 0.5: 29.1 fps average in game, lowest 5 s window 22.6. The shader fixes and `LARP_PAD_KENAR` are not measured in game yet.
