# Changelog

Changes of this fork (`iceboerg00/larp-amd`) on top of [larpcity/larp](https://github.com/larpcity/larp)
(formerly `gamingwithhomie/larp`).
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Fixed
- **HDR when the first GPU is the integrated one.** `LARP_HDR=1` read adapter 0, output 0. On a Ryzen 7 9800X3D that is the iGPU (400 nits, about 254 full frame), so the RX 9070 XT's display was never queried. The layer now walks every adapter and output and keeps the HDR output with the highest peak.

### Added
- Troubleshooting: an RX 9070 XT stays black until `wave_lanes = 32` (the next start retranslates every shader, 20 to 30 minutes). A first cutscene stalls the frame and the audio together while a new pipeline compiles (about 10 to 18 fps, gameplay still at 60, fine once cached). `LARP_PIPELINE_WAIT_MS=8` skipped a one-shot skin shader and left it glossy until the next launch with the variable unset.

## [2026.12.05-amd-4.1] – 2026-12-05

### Fixed
- A GPU fault or TDR during a synchronous host submission no longer leaves the game hung with no log line in
  release builds: that wait now runs in 1 s slices like every other GPU wait and ends the run with the
  device-removed report. `LARP_SUBMIT_WAIT_INFINITE=1` restores the old wait.
### Documentation
- Troubleshooting: a clean run of `2026.12.06-amd-4.3-test1` on an RX 6600 XT (RDNA 2, 8 GiB) with
  10 055–11 220 draws a frame and no `device removed`, the VRAM peak at 8 019 MB on the Series S
  profile, the `12.2 fps` world frame whose 82 ms are two thirds outside the GPU, and the
  `settings.ini` values the layer refuses (`bvh_quality = off`, `upscaler_sharpening = on`).
- Linux/Proton: host ray tracing turns on without Microsoft's `d3dcompiler_47`. The passes of ours that
  copy, decode and place the triangles' positions were written with `ByteAddressBuffer` methods, which Wine's
  built-in `D3DCompile` (vkd3d-shader) lacks (`E5005 Method 'Load4' is not defined`); they now use structured
  word buffers on the same root views, as the indirect pass does. Not yet tested in the game (#898).
Shader recompile: yes. Translations change on AMD only (revision `amd_repeated_tests`).

### Fixed
- AMD RX 7000 (seen on an RX 7900 XTX, driver 32.0.32029.2010): ray-traced reflections and shadows
  of people and animals showed bogus shapes (#847, #418, #613). The ray-tracing skinning step for
  them (compute dd24ff46af3ae6ee, `CSComputeSkinningPedVelocity`) wrote no vertices: AMD's compiler
  took a test the program makes twice (`count == 0`, around a "not found" join) the wrong way, and
  every thread returned. On AMD the translation now folds the repeated test away
  (`Module::thread`, part of `FACTS`); no other program of the title changes.
### Added
- F10 menu: a Mods page (with `LARP_MOD_MENU=1`) lists the `mods\` files and whether each loaded or failed (with the
  Windows error), and switches one off or on for the next start through `disabled.txt` beside it; the loader skips
  the names listed there. `disabled.txt` is honoured whether or not `LARP_MOD_MENU` is set, and a name listed in any
  mods folder's list is off everywhere; a file with the same name in a later folder is shown as skipped.
### Changed
- README and docs point to this fork's releases and issues instead of upstream's, describe the
  4.5.1 package and launcher, and no longer tell users to delete `Larp\cache` after an update:
  translations are keyed on the translator and the driver refuses pipelines of another driver.
- README: a warning against running commands posted in issue comments.
- Crash report form: build, GPU family and exit code as fields, a search-first checklist; blank
  issues off.

### Added
- CI (GitHub Actions, Windows): build, clippy and the workspace tests on every push to `main` or
  a `hotfix/**` branch and on every pull request.
- A feature request form (blank issues are off).

## [2026.12.06-amd-4.5.1] – 2026-12-06

Fixes for 4.5. Shader recompile: yes (about 16 minutes to the title screen on an RX 7800 XT with a
5800X3D in a fresh folder). Tested on an RX 7800 XT only; not on RX 6000, RX 9000 or NVIDIA.

### Known issues
- **RX 9060 XT / 9070 / 9070 XT: crash at `amdxc64.dll+0x861b9f` while pipelines compile**
  (exit -1073741819, #348). Comes from 4f38159 (a descriptor joined after a per-lane skip taken
  wave-wide): AMD's shader compiler crashes on compute program `c1eee35dbc50a9ef` in that form.
  4.5 does not have it.

### Fixed
- RX 6000: crash a few seconds into the world (0x887A0006) in the ray-traced shadow pass: a light
  record's heap slot is traced only when it holds a ray-tracing structure (67fafdb, from
  gamingwithhomie/larp v1.1.12-amd).
- RX 9070 XT: crash when frame generation starts under AMD's swap chain: FSR frame generation 3.1
  unless asked (7fdb03c).
- RX 6800 XT: crash right after loading a save (#236): memory on the card is let go as late as in
  4.4 again (a3c5441).
- Water drawn as big blocks at low render resolutions: the water tile generator takes each tile's
  slot on its own (b303146, 70dbed6).
- Shadows and lighting (from v1.1.12-amd): shadow and raster classifiers read their tile flags as
  integers, integer texture reads and buffer atomics typed correctly (0184c6d, 1372c3e, 254533d,
  526e909, 63ccea5, 83b28ca, 2c939d1).
- Borderless fullscreen showed a line of the taskbar where the swap chain is larger than the
  monitor (649ba16, 4938612).
- FSR frame generation stutter, flicker or black frames: paced by larp again by default (AMD's
  swap chain stays an option).
- Keys set on the launcher's Controls tab work: `bindings.ini` with a byte-order mark is read
  (a3c5441).

### Changed
- A descriptor picked after a per-lane branch is used wave-wide, as on the console (4f38159; see
  Known issues).
- GPU crash data on by default, so the world-entry crash fix learns by itself.

### Added
- Upscaler quality "Native": full resolution, FSR or DLSS only smooths edges (f381bee).
- Launcher: a *Game* tab with the in-game menu's (F10) settings, frame generation in one list,
  the game's folder picked with Browse (no `configure.cmd`), *Game's anti-aliasing: Keep*.

## [2026.12.06-amd-4.5] – 2026-12-06

Follows 4.3-test1; 4.4 was not published and its fixes are in this release. Shader recompile: yes.
Tested on an RX 7800 XT only.

### Added
- Intel XeSS frame generation as an option (`xess_fg`; XeSS SDK 3.0.2 downloaded once into
  `bin\xess`, checked against its SHA-256), ported from MrEikka/jaxe.
- AMD Radeon Anti-Lag 2 (`antilag2`), from gamingwithhomie/larp v1.1.11-amd.
- New launcher with *Settings*, *Troubleshooting* and *Controls* tabs (`bindings.ini`).
- F9 panel: CPU, card, RAM, session time, ray tracing, upscaler, render and output size, frame
  generation (from MrEikka/jaxe).
- `options.ini`: `fg_proxy`, `pipeline_hold`, `antilag2`, `xess_fg`, `no_live_quads`,
  `amd_leave_out`, `defer_discards`.

### Fixed
- FSR frame generation without ghosting: runs through AMD's FidelityFX swap chain (`fg_proxy`),
  ported from larp-linux.
- Sharper picture with FSR and DLSS: the game's TAA is skipped under an external upscaler
  (`LARP_KEEP_GAME_TAA=1` keeps it), from gamingwithhomie/larp v1.1.10.
- More fps, fewer hitches (CPU fixes from gamingwithhomie/larp v1.1.9).
- AMD world-entry crash (0x887A0006): the shader the card stopped in is noted and translated in
  the safer form at the next start; the three known pixel shaders always are.
- Faster start with a warm cache (from gamingwithhomie/larp v1.1.11).
- From the unpublished 4.4: RX 9000 crash in the gun shop, boat mission and cutscenes
  (`06a8af4c912176a2` left out); AMD cards told apart by device id; out of memory after 45+
  minutes; stutter every 5 seconds; hang at busy places (from VIctory pull request 466).
- Stability fixes from gamingwithhomie/larp v1.1.3 to v1.1.11.

### Known issues
- XeSS frame generation can drop for a moment and needs about 400 MB more video memory.
- Changing the upscaler mode in the game hitches for 3 to 5 seconds.
- larp uses about 11 GB of RAM.
- Under Wine/Proton on NVIDIA: no `NVRM: Xid 109 (CTX SWITCH TIMEOUT)` / `CardWait` hang in ray-tracing
  transitions. In-place structure updates keep `ALLOW_COMPACTION` and leave out only their post-build
  compacted-size query; its answer comes from the last full build (port of gamingwithhomie/larp pull request
  1690). `LARP_WINE_AS_UPDATE_QUERY=1` keeps the query; Windows unchanged.
### Added
- HUD placement (`centered` / `screen edges`) and HUD scale (100%, 125%, 150%), ported from
  larpcity/larp: `F10` menu, `LARP_HUD_PLACEMENT`, `LARP_HUD_SCALE`. With `virtual_hud = on` in
  `options.ini` (`LARP_EXPERIMENTAL_VIRTUAL_HUD=1`, Series X) they place and scale the whole HUD by a
  new interface stage, on `3440x1440`, `5120x1440` and, for the scale, every 16:9 size (where
  `centered` and `screen edges` are the same). The title starts on the largest stage (its interface
  plane and pool are made once) and the chosen one is applied at a frame reset once it has settled;
  the plane is cropped to the stage when drawn. Where the window's shape is not the output's, the
  stage and the menu's panels follow the stretch Windows applies.
- `5120x1440` and `3440x1440` now go through larpcity/larp's native ultrawide output
  (`NATIVE_OUTPUT`, `ultrawide_output`); the swap chain has the chosen size, not the biggest plane's
  (`output_mode`). `2560x1080` and `3840x1600` keep the fork's own Hor+ patches.

### Not ported
- The world-map mouse of larpcity/larp, and its render scale of 1.0 for the title's own upscaler on
  native ultrawide output (it left no room in the title's heap: black blocks).

## [2026.12.06-amd-4.3-test1] – 2026-12-06 (pre-release)

Test build for AMD Radeon RX 6000 (RDNA 2), on top of 2026.12.05-amd-4.2. Shader recompile: yes.

### Fixed
- RX 6000: the AMD crash fix (`heap_first_lane`) only in pixel shaders; in compute shaders the first
  thread's texture index went to every thread (crashes with damage effects and in cutscenes, #13;
  probably the green water and lights) (5d7f95f).
- RX 6000: compute 3e28ebd6128bd351 (first-cutscene crash) has its heap indices marked non-uniform,
  on by default on RX 6000; `LARP_HEAP_NONUNIFORM` / `heap_nonuniform` to change the list (39da78c).
- A second descriptor heap keeps its table until the GPU has run the list (22dd01b, from
  gamingwithhomie/larp a3eef66).
- Unfilled indirect draw and mesh records run empty; direct mesh dispatches are capped (e670613,
  from gamingwithhomie/larp 037e2b7).
- Boat mission: no hang after the binoculars scene (a128ae1, from gamingwithhomie/larp PR #103).
- Pipeline wait no longer drops one-time colour-table and skin draws (fea84bb, from
  gamingwithhomie/larp c048b3a, #335).
- The device-removed data is logged before a crash stops the game (464871e).

### Added
- First-person view: F7 or the F10 menu (1337ebc, from gamingwithhomie/larp PR #86).
- F10 menu: mouse and keyboard (Darner) on and off (464871e).
- Frame generation without the HUD in the generated frames (d2a20de, from gamingwithhomie/larp
  PR #84); off by default in the package (`fg_hudless`) after a crash report (#56).
- `LARP_DSP_GAIN` and `LARP_DSP_CONVOLVE=0` against crackling sound (e49298a).
- Package: launcher options Pipeline wait, CPU cores, Shader compile threads; `options.ini` keys
  `pipeline_wait`, `cpu_cores`, `compile_threads`, `heap_nonuniform`, `fg_hudless`, `leave_out`.

## [2026.12.05-amd-4.2] – 2026-12-05

Back to the base that worked: **2026.12.05-amd-3 with the RX 6000 fix of test build 3**. amd-4 and
amd-4.1 (upstream v1.1.0 merged) left characters drawn as their hair alone for some players and are
withdrawn; their changes come back one at a time once that is found. Built on gamingwithhomie/larp
v1.0.10.

### Fixed
- **AMD Radeon RX 6000 (RDNA 2) crash** ("device removed", exit -2005270523) a few seconds after
  entering the world: descriptor heap indices are read as one value for the wave before their handle
  is made (`heap_first_lane`, `LARP_HEAP_FIRST_LANE`). On by default on RX 6000 (AMD cards without
  byte offset views); `on` in `options.ini` (or the launcher) also on other AMD cards, which helped an
  RX 9000 that crashed at the gun shop. Found and measured on an RX 6750 XT by a tester.

### Added
- **Launcher** (`launcher.cmd`): a window to pick the console, frame rate, the AMD crash fix, mouse and
  keyboard, shader wave width, FSR frame generation version and GPU crash data, then start the game;
  it can also zip the logs for a bug report. Everything is kept in `options.ini`.
- `logs\system.log` at each start: graphics card and driver, CPU, RAM, Windows (no user names).
- `mesh_counts = exact` (`LARP_MESH_COUNTS`), a test switch ported from Darner; off, it did not fix
  the RX 6000 crash.

## [2026.12.05-amd-3] – 2026-12-05

Same `larp.exe` as 2026.12.05-amd-2; the package changes.

### Added
- **`gpu_debug = on`** in `options.ini` (`LARP_D3D12_DRED=1`): for each list of commands the runtime
  keeps how far the card came and the shader programs it ran, so a crash ("device removed",
  "device hung") names them in `logs\play.log` instead of "no breadcrumbs". Costs some speed;
  turn it on only to send a log of a crash. Off by default.

## [2026.12.05-amd-2] – 2026-12-05

Based on gamingwithhomie/larp up to **v1.0.10**.

### Added
- **Darner mouse and keyboard** as an option (`darner_mouse = on` in `options.ini`, or `LARP_MNK=1`):
  the mouse turns the camera 1:1 instead of emulating the right stick; mouse buttons follow the seat
  (on foot, driving, flying). Click into the window to capture the mouse, **F6** lets it go and takes it
  back, **[** and **]** change the sensitivity. Off by default; when on, the built-in mouse and keyboard
  is not used. Port by IndianStalker of Darner's code (GPL-3.0).
- **`bindings.ini`** beside `series-x.cmd` is read for the Darner keys without a switch
  (`LARP_MNK_BINDINGS` still wins). The package ships one with Darner's defaults.
- **Borderless fullscreen** in the F10 menu (on/off, takes effect at once, `LARP_BORDERLESS`).
  Alt+Enter still switches.
- **FSR frame generation version** can be pinned: `fsr_fg_version = 3.1 | 4.0` in `options.ini`
  (`LARP_FSR_FG_VERSION`). A pin the runtime refuses falls back to its own pick.
- **`LARP_FSR_VERSION=3`** pins the FSR upscaler to 3.1.6 (from gamingwithhomie's `amd-test`).
- `options.ini`: `wave_lanes`, `darner_mouse`, `fsr_fg_version`.
- The pipeline progress panel says that you can continue once the pipelines are compiled.

### Changed
- **English is the default language.** The OS language only when asked for (`LARP_LANGUAGE=auto`);
  any language can still be picked in F10.
- Merged gamingwithhomie/larp v1.0.7 to v1.0.10: water surface mosaic fix, letterbox/pillarbox on
  16:10, 21:9 and 32:9 monitors, faster pipeline prewarm, indexed DirectStorage checks, phone call
  audio, custom resolution fix, 7 UI languages, smoother built-in mouse look, stable shader cache keys
  across line endings.

### Fixed (AMD Radeon)
- **Faces and water:** compute programs that a card with 64-lane waves refused to translate (they were
  dropped, 14 dispatches per frame) are now tried without their early-outs and skips, and, if still
  refused, translated with the forms for 32-lane waves that are tested on NVIDIA. Every program that
  translated before stays as it was.
- Four replacement shaders made for 32-lane waves declare `WaveSize(32)`, so an AMD card runs them as
  NVIDIA does.
- **BVH builder atomic UAV fences** on AMD (`LARP_BVH_FENCES=0|1` overrides; from gamingwithhomie's
  `amd-test`, a port of VIctory-Belobug-AMD / Darner).

### Notes
- Use the **complete ZIP**: `bin\larp.exe` belongs to the `bin\shader-replace` of the same package.
- The first start translates every shader once (20 to 30 minutes).
- Known: with frame generation on as a Series X, the HUD wobbles (it goes through the interpolation);
  as a Series S it does not.
- Tested on an AMD Radeon RX 7800 XT (RDNA 3) with ray tracing on.

## [2026.12.05-amd-fix] – 2026-12-05

Based on gamingwithhomie/larp `1c2a608` with its changes up to `d5656ef3`.

### Fixed (AMD Radeon)
- **Black picture:** the descriptor heap is 1,000,000 views on every card, as on NVIDIA. On AMD it was
  2,097,152, while the replacement shaders have the slots of a 1,000,000-view heap built in (the null
  slots 606,782 and 999,999 and the heap view at 606,783): lighting and ray-traced shadows read other
  views and the picture came out black. `LARP_VIEW_HEAP=uncapped` keeps the larger heap.

### Added
- `LARP_HOST_MAX_WAVE` (32 or 64): the wave width the shader translator assumes; the card's widest by
  default.

### Notes
- The first start translates every shader once.
- Tested on an AMD Radeon RX 7800 XT (RDNA 3) with ray tracing on.
