# Troubleshooting, Exit Codes & Crash Address Self-Diagnosis

Use this guide to diagnose any startup error, exit code, or mid-game crash in seconds using the logs in your larp-amd folder (`logs\play.log` and `data\7952987A\crashes.log`).

The launcher's **Problems** tab has one-button fixes for the most common symptoms. This document covers what happens under the hood and what to do when the launcher's fixes are not enough.

---

## 1. Quick Exit Code Lookup Table

| Exit Code (Decimal) | Hex Code | Meaning | Primary Fix |
|---|---|---|---|
| **`-2005270523`** | `0x887A0005` | `DXGI_ERROR_DEVICE_REMOVED` (GPU hung / driver reset) | **NVIDIA:** Run `larp.exe nv-profile --mb 2048` (or `1024`) as Admin.<br>**AMD / Low VRAM:** Use Series S in the launcher, lower `stream_budget`, delete `cache`. |
| **`-1073741819`** | `0xC0000005` | Access Violation (most common during shader compile on **AMD RX 9060 XT / 9070 / 9070 XT**) | Fixed in larp-amd 4.6. On older builds: **Problems → Shader wave width → 32** in the launcher. **Delete `cache`** and relaunch. |
| **`-1073740791`** | `0xC0000409` | Intentional abort (`WaterTarget: no host copy of the texture; stopping`) | **Laptops/Dual-GPU:** Force `bin\larp.exe` to **High Performance GPU** in Windows Graphics Settings.<br>**8 GB GPUs:** Use Series S in the launcher and set `stream_budget = 2500` in `options.ini`. |
| **`-2147483645`** | `0x80000003` | Engine breakpoint / assertion (`int3`) | Check the `+0x...` offset in `data\7952987A\crashes.log` against **Section 3** below. (Usually missing `ttdb_graphics.ttpf` or custom `resolution` in `settings.ini`). |
| **`-2005270523`** | `0x887A0005` | `DXGI_ERROR_DEVICE_REMOVED` (GPU hung / driver reset) | **NVIDIA:** Run `larp.exe nv-profile --mb 2048` (or `1024`) as Admin.<br>**AMD / Low VRAM:** Pick Series S in the launcher and lower `stream_budget`. |
| **`-1073741819`** | `0xC0000005` | Access Violation (most common during shader compile on **AMD RX 9060 XT / 9070 / 9070 XT**) | At `amdxc64.dll+0x861b9f` with 4.5.1: known regression, see [#348](https://github.com/iceboerg00/larp-amd/issues/348) and **Section B** below. Deleting `Larp\cache` does not fix it. |
| **`-1073740791`** | `0xC0000409` | Intentional abort (`WaterTarget: no host copy of the texture; stopping`) | **Laptops/Dual-GPU:** Force `Larp\bin\larp.exe` to **High Performance GPU** in Windows Graphics Settings.<br>**8 GB GPUs:** Use `series-s.cmd` and set `stream_budget = 2500` in `options.ini`. |
| **`-2147483645`** | `0x80000003` | Engine breakpoint / assertion (`int3`) | Check the `+0x...` offset in `Larp\data\7952987A\crashes.log` against **Section 3** below! (Usually missing `ttdb_graphics.ttpf` or custom `resolution` in `settings.ini`). |

---

## 2. Detailed Fixes for Common Errors

### A. `exit -2005270523` (`0x887A0005` / `0x887A0006` Device Removed)
- **On NVIDIA GPUs:** Almost always caused by NVIDIA's default **512 MiB shader heap** filling up once ~2,200+ ray-tracing/compute pipelines are loaded right after the loading screen.
  - **Fix:** Open **PowerShell as Administrator** and run one command:
    ```powershell
    & "C:\path\to\larp-amd\bin\larp.exe" nv-profile --mb 2048
    ```
    *(Use `--mb 1024` on 8 GB cards.)* Verify it applied by running `& "C:\path\to\larp-amd\bin\larp.exe" nv-profile`.
  - Make sure **Resizable BAR** is enabled in BIOS and Windows **Hardware-Accelerated GPU Scheduling (HAGS)** is on.
- **On AMD GPUs (e.g., RX 6700 XT / 6900 XT / 7000 / 9000):**
  - Set the console to **Series S** in the launcher's Start tab (Series X allocates significantly larger heaps and ray-tracing pools).
  - Delete the `cache` folder after updating drivers or `larp.exe`.
  - Launch with **`series-s.cmd`** first (Series X mode allocates significantly larger heaps and ray-tracing pools).
  - No need to delete `Larp\cache` after updating drivers or `larp.exe`: changed translations and pipelines of another driver are rebuilt by themselves.
  - In `options.ini`, set `stream_budget = 2500` (for 8–12 GB cards) to prevent VRAM eviction hangs during world entry.
  - **Removed a few seconds after entering the world, every run (`0x887A0006`):** from the AMD build the pixel shaders that triggered this are translated in another form by default (`LARP_NO_LIVE_QUADS`, #353). The log says so at start: `shader translation: killed pixels leave at the kill, not with their quad`. If that line is missing on an AMD card, the wrong build is running. The first start after updating translates the shaders and recompiles most pipelines once.

### A2. RX 6000 (RDNA 2) on 8 GiB: what a clean run of the world looks like

`v2026.12.06-amd-4.3-test1`, Radeon RX 6600 XT 8 GiB (gfx1031), Adrenalin `32.0.21045.29003`,
Ryzen 5 5600, 32 GiB, Windows 11, `series-s.cmd` with `1920x1080` FSR Quality, Frame Generation off
for most of the run and **FSR 2x on and off three times inside the game**.

- **No `device removed` at all.** The world streamed for 8 minutes with **10 055–11 220 draws a
  frame** (the RX 6650 XT report in
  [#64](https://github.com/iceboerg00/larp-amd/issues/64) sees the same order of magnitude) and the
  run ended with the window closing, not with a crash. `crashes.log` was not touched.
- **VRAM does reach the 8 GiB line.** The card's dedicated use peaked at **8 019 MB** with the
  frame at `5 fps / 187.9 ms` for that instant, then came back. `stream_budget = default` (the
  title's own Series S budget of 3 977 MB of streamed textures) is what let it get there: for an
  8 GiB card start at **`stream_budget = 2400`** and raise it only if F9 shows the VRAM row with
  headroom.
- **What the CPU costs, not the GPU.** In the world with the pipeline queue at zero (`0 being
  made`, `0 dropped`, `0 indirect`): `12.2 fps, 81.9 ms/frame (6.9 ms preparing; 7.0 ms on the
  GPU), 7 425 draws/frame`. Two thirds of the frame is on the title's side with several thousand
  draws a frame on this CPU, so `pipeline_wait` is not what is slow there.
- **`settings.ini` values the layer refuses** are said in `play.log` as
  `` `off` is not a value of bvh_quality (default, low, medium, high, ultra), ignored `` and
  `` `on` is not a value of upscaler_sharpening (default, off, 0.1 … 1), ignored ``. Write
  `bvh_quality = low` (there is no `off`) and a number from `0.1` to `1` for the sharpening;
  `off` for the upscaler itself is `upscaler = off`.
- **Breakable-glass prepass.** Seven pipelines are skipped on AMD by default
  (`pipeline: left out … AMD amdxc64 breakable-glass prepass crash workaround`); that is the
  `LARP_AMD_GLASS_PREPASS` workaround (see `docs/environment-variables.md`) and not a fault of the
  RX 6000 run.

### B. `exit -1073741819` (`0xC0000005`) on AMD RX 9060 XT / RX 9070 / RX 9070 XT
- **4.5.1 crashes at `amdxc64.dll+0x861b9f` while pipelines compile (known regression, [#348](https://github.com/iceboerg00/larp-amd/issues/348)):**
  - **Cause:** 4.5.1 takes a descriptor joined after a per-lane skip wave-wide (commit `4f38159`); AMD's shader compiler crashes on what that makes of compute program `c1eee35dbc50a9ef`, although its DXIL validates. 4.5 does not have the change.
  - **What to do:** use 4.5 until a release with the fix is out, and follow #348 (add your card, driver and logs there rather than opening a new issue). The cache is not the cause: deleting `Larp\cache` does not help, and no script posted in a comment does either.
- **Older builds:** AMD's `amdxc64.dll` shader compiler had two null-pointer crashes on RDNA 3/4 drivers, fixed in current releases:
  1. When a buffer's `getDimensions` size query shared a uniform heap handle with the buffer's loads.
  2. When compiling pixel shader `cad3ecfdcdcf2a7d` (breakable-glass alpha prepass).
- **Fix:**
  1. Update to the latest [larp-amd release](https://github.com/iceboerg00/larp-amd/releases/latest) (fixed in 4.6).
  2. **Delete the entire `cache` folder** (mandatory — otherwise previously cached DXIL before the fix will still be fed to `amdxc64.dll`).
  3. Relaunch from the launcher.
  4. On older builds without the fix: set **Problems → Shader wave width → 32** in the launcher.
  5. If a specific shader hash still faults on an experimental AMD driver, you can skip it via `$env:LARP_LEAVE_OUT = '<16-char-hex-hash>'`.
- If a specific new shader hash still faults on an experimental AMD driver, you can skip it via `$env:LARP_LEAVE_OUT = '<16-char-hex-hash>'`.

### C. `exit -1073740791` (`WaterTarget: no host copy of the texture; stopping`)
- **Cause:** `larp` could not allocate the host D3D12 texture/readback copy for `WaterTarget` at startup.
- **Fix 1 (90% of cases — Laptops & Desktop CPUs with iGPUs like Ryzen 7000/9000 or Intel non-F):**
  - Windows routed `larp.exe` to your integrated Radeon/Intel graphics instead of your dedicated GPU.
  - Go to **Windows Settings > System > Display > Graphics**, click **Add desktop app**, browse to `bin\larp.exe`, and set it to **High Performance**.
- **Fix 2 (Tight VRAM on 6–8 GB GPUs):**
  - Set the console to **Series S** in the launcher.
  - Edit `options.ini` and set `stream_budget = 2000` (or `2500`).
  - Close VRAM-heavy background apps (web browsers, Wallpaper Engine, hardware-accelerated overlays).

### D. `Error: no replacement shaders: none of these folders exists`
- **Cause:** You ran `larp.exe` outside the larp-amd package folder (or compiled from source and ran `target\release\larp.exe` directly without `LARP_SHADER_REPLACE`).
- **Fix:** Copy `larp.exe` into your larp-amd package's **`bin\`** folder (right beside `shader-replace\`, `dlss\`, and `fsr\`), and start the game via `launcher.cmd`.

### E. Command Prompt Opens and Closes Immediately
- **Cause:** `options.ini` has an invalid value (`frame_rate` only accepts `30`, `40`, or `60`), the launcher has not been pointed at a game folder yet, or you double-clicked `larp.exe` directly.
- **Fix:** Open `launcher.cmd`, check that the Start tab points at a valid game folder, check `options.ini`, and if the launcher still fails, open a Command Prompt in the larp-amd folder and run `launcher.cmd` from there to read any error message printed.

---

## 3. Diagnosing `exit -2147483645` (`0x80000003`) by Exact Crash Offset

Whenever the game exits with **`-2147483645`**, open **`data\7952987A\crashes.log`** in Notepad and look at `#0` at the end of the file:
```text
larp: unhandled exception 0x80000003 at larp-image-b99f876b74d4a77f.dll+0x3e42541
```
Match the **`+0x...`** offset after `dll` to the table below:

### `+0x3e42541` — Crashes a Few Seconds After the Title Screen
- **Registers:** `rcx = 0x1f31873945e`, `rsi = 0xf98c39ca2f0cd62a`, `rdi = 0x29db39a8e9fc1f17`
- **Exact Cause:** Your game folder is missing **`data\ttdb\graphics\ttdb_graphics.ttpf`** (exact size **`34,411,776` bytes**). Certain repacks/downloads only have `ttdb_peds.ttpf`, `ttdb_props.ttpf`, and `textures_loose.ttpf` inside `data\ttdb\` with no `graphics\` subfolder. When the game looks up a graphics texture database key while entering the world, it hits this breakpoint.
- **Fix:** Check `<game_dir>\data\ttdb\graphics\ttdb_graphics.ttpf`. Restore/recheck that file from a complete game package.

### `+0x247af2d` — Crashes Immediately at Startup (`System Init, Frame 0`) After Changing Resolution
- **Exact Cause:** Changing `resolution` in `data\7952987A\settings.ini` or the `F10` menu away from the console preset's native output size (`3840x2160` on Series X, `1920x1080` on Series S) — such as forcing `2560x1440` or `1920x1080` on Series X, or forcing an ultrawide size — causes the engine's UI render-target pool check to assert.
- **Fix:**
  1. Open `data\7952987A\settings.ini` and **delete the `resolution = ...` line** so the game boots again.
  2. Keep Output Resolution at default and use **`Upscaler Scale`** in the `F10` menu (`DLSS Quality` / `Balanced` / `Performance`) to adjust internal rendering resolution.
  3. For **21:9 / 32:9 Ultrawide**, use the launcher's Graphics tab (ultrawide is supported in larp-amd).

### `+0x2473e88` — Crashes Seconds After the First Frame, at a High Render Size
- **Registers:** `rcx = 0x80000000`, `rax` above it (for example `0x975d0000`)
- **Exact Cause:** The title's render-target alias pool is full: the render targets it needs at one step (`rax`) are more than the pool larp gives it (`rcx`, 2 GiB in v1.3.0 and v1.3.1-rc.2). Seen on Series X at `3840x2160` with `upscaler_mode = native` and every `[untested]` quality option at `ultra`.
- **Fix:** Fixed on the v1.3.1 release line from v1.3.1-rc.3: the pool is now as large as the title can count (4 GiB less 64 KiB; addresses only, no memory). On an older build, lower the render size (`upscaler_mode = quality` or `balanced`) or set the `[untested]` quality options in `settings.ini` back to `default`.

### `+0x2219650` — Crashes During Boot Screens on Series S
- **Registers:** `rdx = rdi = 0x882000`, `r8 = rsi = 0x10000`
- **Exact Cause:** Series S mode does not support native `1920x1080` DLAA (`upscaler_scale = 1.0`).
- **Fix:** Open `data\7952987A\settings.ini` and change `upscaler_scale` to `quality` (`0.67`) or `performance` (`0.5`), or switch to Series X in the launcher.

### `+0x2237178` or `+0x2237320` — Crashes Within 1 Second (`System Init, Frame 0`)
- **Exact Cause:** Package mount failure — `appdata0.rpf` is missing, corrupted, renamed (e.g. `appdata0 (1).rpf`), or the title executable is in a parent folder above the `.rpf` files.
- **Fix:** Keep the title executable in the exact same directory as `appdata0.rpf` and the other `.rpf` archives, and re-browse to it in the launcher.

### `+0x1ce6e13` or `+0x29defb1` — Crashes During Boot or 1–4 Minutes Into Loading Screen
- **Exact Cause:** Truncated or zero-filled `.rpf` files (often `pack\story000_restofworld\story000_restofworld.rpf` or `levels.rpf` from a paused/resumed torrent download that still shows the right file size).
- **Fix:** Run a **Force Recheck** in your torrent client on the game folder to repair corrupted blocks.

### `+0x4dcbc9d` — Crashes About 15 Seconds After Launch (`Frame: 82`)
- **Registers:** `rax = 0x17fb0`, `rbx = 0x50`, `rsi = r8 = 0x6c0`
- **Exact Cause:** The game could not set up your default playback device (it uses Windows spatial audio, `ISpatialAudioClient`, on it) and went on without an audio output. In that mode its audio mix takes the audio stream lock and returns without giving it back (a bug the game has that a console never reaches). The audio thread then waits on that lock forever, nothing empties the effect command buffers the game fills every tick, and the game breaks when one is full.
- **Fix:** Fixed in larp: the game's early return now goes through its own unlocking exit, so the game keeps running. It has no sound while it has no output, and the log says so (`audio: the title found no audio output it could use`); it may stay silent until the playback device changes or you restart the game. What may help: on the one PC where this was seen, the default playback device had never had its spatial sound set, and setting it once (**Settings → System → Sound → your device → Spatial sound → Windows Sonic for Headphones**, then back to **Off** if you like) made the game's setup succeed from then on.

### `+0x2279daa` — Crashes Minutes Into Play at a Scripted Streaming Wait (Prologue, Prison → Heist, Bank Heist)
- **Seen on:** 6 GB and 8 GB cards, with the streaming budget lowered well below the title's (one report also ran `series-x.cmd` on an 8 GB card).
- **Exact Cause:** The title's own streaming deadlock check. The game is paused for a scripted prestream while its stream pool is full, the queued requests stop moving, and the title breaks. The pool is full because its budget is far below what the title is sized for: the title's own budget is just under 4000 MB with `series-s.cmd` and just under 6000 MB with `series-x.cmd`. On cards with less than 10 GiB of dedicated VRAM, larp lowers it automatically to a third of the card's memory (`play.log`: `streamed memory: the title's pool budget lowered from N MB to M MB`), and a manual `stream_budget` can lower it further. There is no fix in larp yet.
- **What helps (likely, not certain):**
  1. Remove any low manual `stream_budget` from `Larp\options.ini` (set it to `default`). Never set it below the automatic value.
  2. On 6–8 GB cards use `series-s.cmd` (not `series-x.cmd`) and lower **Texture Detail** in `F10` to save VRAM, rather than lowering `stream_budget`.
  3. If it still happens and the card has room (the `card memory` line in `play.log` shows its use below its budget), raise `stream_budget` a few hundred MB above the automatic value at a time.
  4. On 16 GB RAM PCs, give Windows a page file of 16 GB or more on an SSD (one report was nearly out of commit at the crash).

### `+0x2215c35` or `+0x23cf683` — Freeze for 30 Seconds Followed by Crash
- **Exact Cause:** The title's 30-second hang watchdog fired because the main loop stalled (usually heavy first-time shader compilation or disk I/O stall).
- **To see what stalled:** `set LARP_STACKS_AT_KILL=1` prints every thread's stack at the kill. **To ride out a stall:** `set LARP_TITLE_WATCHDOG=0` tells the watchdog to quit (a real hang then no longer ends by itself).
- **Fix:** Relaunch — already-compiled pipeline blobs in the `cache` folder are kept, so the next start picks up right where it left off.

---

## 4. Visual, Audio & Input Quirks

- **Controller / Keyboard / Mouse Doesn't Respond at Title Screen:**
  - Wait for the pipeline compilation counter at the top of the screen to finish. Input is intentionally held until all queued pipelines finish compiling.
  - If a controller still doesn't respond afterward, close **Steam** (Steam Input hijacks controllers) and **DS4Windows** (not needed — DualSense & DS4 work natively).
- **1440p Monitor Shows a White Picture When Pressing `Alt+Enter` on Series X:**
  - Wait for the pipeline compilation counter at the top of the screen to finish! Input is intentionally held until all queued pipelines finish compiling.
  - If a controller still doesn't respond afterward, close **Steam** (Steam Input hijacks controllers) and **DS4Windows** (not needed — DualSense & DS4 work natively in Enhanced `larp.exe`).
- **RX 9000 picture is black:**
  - On an RX 9070 XT the frame stayed black until `options.ini` had `wave_lanes = 32`. The next launch retranslates shaders and can sit on the compile counter for 20–30 minutes.
- **A new cutscene drops frames and the audio stutters with them:**
  - The title thread compiles that graphics pipeline before the frame can present, so the picture and the audio stall together. On an RX 9070 XT that was a drop to about 10–18 fps the first time through a cutscene, with gameplay still at 60, and the same scene is fine once the pipeline is cached. `LARP_PIPELINE_WAIT_MS=8` removed the stall and skipped a one-shot skin shader, which stayed glossy until the next launch with the variable unset.
- **1440p Monitor Shows a White Picture When Pressing `Alt+Enter` on `series-x.cmd`:**
  - Known quirk when stretching a `3840x2160` Series X swapchain via `Alt+Enter` on certain `2560x1440` displays (opening the pause menu temporarily restores it).
  - **Workaround:** Play in the normal window (Windows DWM scales it cleanly without white-out), use a third-party borderless window utility (e.g. Borderless Gaming), or switch to Series S in the launcher.
- **Missing Voices / Audio During Phone Calls:**
  - Fixed in larp-amd — ported full `DECODE_CONVERT_OPUS` and `CONVERT_PCM` sample-rate conversion along with XMA2 overlap-buffer carry/resume. Update to the [latest release](https://github.com/iceboerg00/larp-amd/releases/latest).
  - *(Note: if the caller icon or subtitles shimmer/flicker while FSR Frame Generation is enabled, try toggling **Frame Generation: Off** in `F10` or in the launcher's Graphics tab.)*
- **Windows Defender Flagging `larp.exe` / the zip:**
  - **Fixed in current [releases](https://github.com/iceboerg00/larp-amd/releases/latest)** (upstream `v2026.12.05-enhanced-v5`) — ported full `DECODE_CONVERT_OPUS` and `CONVERT_PCM` sample-rate conversion (`xapu.dll`) along with XMA2 overlap-buffer carry/resume (`acphal.dll` / `larp-formats`). Replace `Larp\bin\larp.exe` with the latest release.
  - *(Note: if the caller icon or subtitles shimmer/flicker while FSR Frame Generation is enabled, try toggling **Frame Generation: Off** in `F10`.)*
- **Windows Defender Flagging `larp.exe` / `larp.zip`:**
  - False positive: `larp.exe` is an unsigned Rust compatibility layer that maps and patches an Xbox PE executable in memory, which triggers generic heuristic detections. Full GPL-3.0 source is in this repository if you prefer to audit and run `cargo build --release -p larp` yourself.
- **GTX 10-Series (Pascal, e.g., GTX 1080 Ti) / Older GPUs Without DXR or Mesh Shaders:**
  - The game heavily uses DirectX 12 Ultimate features (Shader Model 6.6, hardware ray tracing / DXR, tiled resources). Cards without mesh shaders (GTX 10-series, GTX 16-series, RX 5000, Vega) are not supported.
- **Linux / Proton (`vkd3d-proton`):**
  - Supported: see **[docs/linux.md](linux.md)**. `host device: no D3D12 device ... Invalid parameter` followed by `WaterTarget: no host copy` means Wine's own D3D12 was used: set `WINEDLLOVERRIDES="d3d12,d3d12core,dxgi=n,b"` (`scripts/run-linux.sh` does).
  - larp-amd targets Windows 10/11 x64 D3D12 directly. For Linux/Proton, **Darner** currently includes dedicated Wine/Proton `/dev/shm` memory and compiler workarounds.

---

## 5. How to Report a Bug Properly (`larp zip-logs`)

If your issue isn't solved above, bundle your logs safely (this **automatically strips your Windows username** from all paths):

1. In the launcher, press **"Zip logs for a report"**. Or, from the command line:
   ```powershell
   & "C:\path\to\larp-amd\bin\larp.exe" zip-logs
   ```
2. Find the generated `larp-logs-<timestamp>.zip` inside the `logs\` folder.
3. Open a new issue at **[github.com/iceboerg00/larp-amd/issues](https://github.com/iceboerg00/larp-amd/issues)** and attach:
   - The `larp-logs-*.zip` file
   - Your **GPU model + VRAM**, **driver version**, **CPU**, and **RAM**
   - Which **console** you play as (Series X or Series S)
2. Find the generated `larp-logs-<timestamp>.zip` inside **`Larp\logs\`**.
3. **Search the [open issues](https://github.com/iceboerg00/larp-amd/issues) first** with your exit code or crash address (for example `861b9f`); if one matches, add your report there.
4. Otherwise open a **[new issue](https://github.com/iceboerg00/larp-amd/issues/new/choose)** with the crash report form and attach:
   - The `larp-logs-*.zip` file
   - Your **GPU model + VRAM**, **driver version**, **CPU**, and **RAM**
   - The console you picked (**Series S** or **Series X**)
