# Setup, Quick Start & Save Migration Guide

> **Important:** This repository contains **only** the open-source `larp.exe` compatibility layer (`GPL-3.0-or-later`). It contains **no** game files, assets, or proprietary SDK DLLs.

---

## 1. Prerequisites & Folder Layout

To run a title, you need **two things**:
1. **Your unpacked game folder** containing the title executable, the `.rpf` archives (`appdata0.rpf`, `common.rpf`, `levels.rpf`, etc.), and `data\ttdb\graphics\ttdb_graphics.ttpf` (`34,411,776` bytes).
2. **The larp-amd release package** (one zip from [Releases](https://github.com/iceboerg00/larp-amd/releases/latest)).

> [!WARNING]
> **Do not run `larp.exe` in an empty folder!**
> Downloading *only* `larp.exe` from GitHub Releases without the rest of the package will fail immediately with:
> `Error: no replacement shaders: none of these folders exists: ...\shader-replace`
> Always extract the full release zip first. If updating from a previous version, unpack into a new folder and copy your old `data\` folder into it (your saves and settings).

Expected folder layout after extracting the release zip:
```text
larp-amd\
├── launcher.cmd
├── options.ini
├── bindings.ini          (optional — see docs/controls.example.ini)
├── mods\                 (optional — drop .dll / .asi mods here)
└── bin\
    ├── larp.exe
    ├── SDL3.dll
    ├── dlss\
    ├── fsr\
    └── shader-replace\
```

---

## 2. Step-by-Step First Launch

### Step 1 — Open the launcher
Double-click **`launcher.cmd`** in your larp-amd folder. It opens a window with four tabs: **Start**, **Graphics**, **Controls**, and **Problems**.

### Step 2 — Point to your game folder
On the **Start** tab, press **Browse...** and select the folder containing your game files. Then press **"Use the recommended settings for this PC"** — the launcher picks the console (Series X on 12 GB+ cards, Series S on 8–10 GB) and graphics settings that fit your card.

### Step 3 — Laptop / Dual-GPU Users: Force Dedicated GPU
If your PC has both an integrated GPU (Intel/AMD) and a dedicated GPU, Windows may route `larp.exe` to the integrated one, causing **`exit -1073740791` (`WaterTarget`)** on startup:
1. Open **Windows Settings > System > Display > Graphics**.
2. Click **Add desktop app** and select `bin\larp.exe` inside your larp-amd folder.
3. Set GPU preference to **High Performance** (your dedicated GPU).

### Step 4 — Apply the NVIDIA Shader Heap Fix (NVIDIA GPUs only)
NVIDIA's D3D12 driver defaults to a **512 MiB shader heap**, which causes **`exit -2005270523` (`0x887A0005` Device Removed)** right after the loading screen.

Open **Windows PowerShell as Administrator** and run one line:

#### RX 6600 (8 GB) on Linux with Proton and Mesa RADV

If the card fills during play, try putting command buffers in system RAM. For a Steam launch, set `RADV_PERFTEST=nosam %command%` in **Launch Options**. For a shell launch, prefix your usual Series S command with `RADV_PERFTEST=nosam`. If you already set `RADV_PERFTEST`, add `nosam` to its comma-separated list. An explicit `sam` takes priority on Mesa 26.2.7.

Tests used a custom Larp build on an RX 6600 and Mesa 26.2.7. In two pairs of fresh launches, the setting freed 696 and 724 MiB of game VRAM. The GPU read the buffers over PCIe. Median frames took 2.1 and 1.8 ms longer.

If this leaves room on the card, try `stream_budget = 3200` in `Larp/options.ini`. This is a limit on streamed textures and geometry. In one Series S save at 1080p with FSR 4 Performance and texture detail two levels down, the game used about 2,742 MiB of that allowance. On two 15-minute walks with the same inputs, raising the limit from 2,500 to 3,200 MiB reduced the number of frames taking at least 100 ms from 14 to 5. Whole-card use peaked at 6,781 of 8,176 MiB with the higher limit. To revert, restore your previous budget and remove the `nosam` option.

> [!NOTE]
> **Do I always launch via `series-s.cmd` or `series-x.cmd`?**
> Yes! Do **not** double-click `larp.exe` directly — `series-s.cmd` and `series-x.cmd` set `LARP_CACHE_DIR`, `LARP_DATA_DIR`, `LARP_DLSS_PATH`, and `LARP_FSR_PATH`. You can right-click `series-s.cmd` or `series-x.cmd` and click **Send to > Desktop (create shortcut)** for one-click launching.
- **12 GB+ VRAM** (RTX 3060 12GB, 3080 12GB, 3090, 4070+, 5070+):
  ```powershell
  & "C:\path\to\larp-amd\bin\larp.exe" nv-profile --mb 2048
  ```
- **8–10 GB VRAM** (RTX 3060 Ti, 3070, 3080 10GB, 4060, 4060 Ti 8GB):
  ```powershell
  & "C:\path\to\larp-amd\bin\larp.exe" nv-profile --mb 1024
  ```

Check the current setting without admin rights:
```powershell
& "C:\path\to\larp-amd\bin\larp.exe" nv-profile
```

### Step 5 — Start the game
Press **Start game** in the launcher. On first launch (or after clearing the cache), **all input is held** until the shader compilation counter at the top of the window reaches 100%. This takes 10–30 minutes the first time; later starts take seconds.

### VRAM guidelines

| GPU VRAM | Console the launcher picks | `options.ini` notes |
|---|---|---|
| **16–32 GB** (RTX 4080/4090/5080/5090, RX 7900/9070 XT) | Series X (4K) | Defaults are fine |
| **12 GB** (RTX 3060 12GB, 4070, 5070, RX 6700 XT / 9060 XT) | Series X (4K) | `stream_budget = 3000` if tight |
| **8–10 GB** (RTX 3070, 4060, 4060 Ti 8GB) | Series S (1080p) | `stream_budget = 2500` (auto if unset) |
| **6 GB** (RTX 2060, 3060 Laptop, 4050 Laptop — *tight!*) | Series S (1080p) | `stream_budget = 1500`, close browsers/overlays |

#### Startup timings

From the package folder, run `bin\larp.exe startup-report` to print a shareable timeline. Under Wine/Proton, invoke the same subcommand with your usual Wine runner from the folder containing `logs/play.log`. The command does not start the game. It finds the newest `logs/play.log` in the usual locations and displays the selected path separately on stderr. Use `--log FILE` for an archived log or a custom launcher directory.

Timings start at the first timestamped line, not at process launch. The queue marker records when earlier pipelines finished being queued, not when pipeline work started. Time after menu input is released can include waiting for the player; the report shows any separately recorded pipeline wait during render setup.

The report includes the build, runtime, console profile, hardware model and memory when the log provides them, but does not include launch arguments, the full environment or raw log lines. The first 3D sample is the first periodic frame report after render setup averaging at least 500 draws per frame. It includes FPS and estimated GPU activity when available. It is a heuristic, **not** the first visible frame of the world. Missing milestones are not inferred, and an incomplete log is not reported as a crash.

---

## 3. In-Game Controls

While running: **F10** opens graphics settings (same as the launcher's Graphics tab), **F9** shows frame rate and memory use.

Mouse and keyboard can be turned on in the launcher's **Controls** tab or with `darner_mouse = on` in `options.ini`. See [docs/controls-and-input.md](controls-and-input.md) for the full key table and customization.

---

## 4. Updating GPU Drivers or `larp.exe` (Clearing Shader Cache)

Whenever you:
- Update your **GPU driver**, OR
- Update `larp.exe` to a new release,

**delete the `cache` folder** inside your larp-amd folder before launching. Old cached pipeline blobs can cause stutters or repeat crashes. *(Deleting `cache` never touches your saves — saves live in `data\`.)*
## 3. Updating GPU Drivers or `larp.exe` (Shader Cache)

You do **not** need to delete `Larp\cache` after updating your GPU driver or `larp.exe`:
- Translated shaders are kept under a key made of the translator's code and settings, so a `larp.exe` with translator fixes translates them again by itself.
- The driver refuses compiled pipeline blobs made by another driver, adapter or build; larp then compiles those pipelines again and replaces the blobs.

Deleting `Larp\cache` only forces a full recompile (it never touches your saves, which live in `Larp\data`). If you want to do it anyway, delete the folder by hand in Explorer.

> **Never run a "cache cleaner" command or script posted in an issue comment** (for example `iex (irm ...)` in PowerShell). Such comments are malware; report them instead.

---

## 5. Migrating Game Saves (Darner / VIctory / FoxHound / other forks)

Saves are **100% compatible** across Darner, VIctory, FoxHound, larp and larp-amd because they all use the same Xbox save container format — **as long as you copy BOTH `saves` and `storage` into the exact folder level**:

1. **Close the game completely.**
2. Open your source save directory:
   - **Darner:** `%LOCALAPPDATA%\darner\data\7952987A\`
   - **VIctory / FoxHound:** `%LOCALAPPDATA%\victory\data\7952987A\`
   - **Other larp forks:** the `data\7952987A\` folder inside that fork's package folder
3. Copy **both** the **`saves`** folder and the **`storage`** folder.
4. Paste them directly into your larp-amd folder's **`data\7952987A\`** so the final paths are:
   - `data\7952987A\saves\`
   - `data\7952987A\storage\`

> [!IMPORTANT]
> If you only copy `saves` without `storage`, or accidentally create an extra nested folder (`data\7952987A\7952987A\saves`), the game will treat the profile as empty, start from scratch, and overwrite it. Always keep a backup copy first.

---

## 6. Building from Source

Windows 10/11 x64, Rust (`rust-toolchain.toml` picks the version), Visual Studio 2022 C++ build tools and the Windows SDK (`dxc.exe`).

```powershell
cargo build --release -p larp
```

Copy `target\release\larp.exe` into the `bin\` folder of a release package. Every `LARP_*` environment variable is listed in [docs/environment-variables.md](environment-variables.md).
1. Close **AmericasLauncher**.
2. Open `<AmericasLauncher>\Data\runners.json` in Notepad.
3. Add a comma `,` after the last `}` entry before the closing `]`, and add:
   ```json
   {
     "id": "larp",
     "name": "Larp (AMD)",
     "gitUrl": "https://github.com/iceboerg00/larp-amd.git",
     "dependencies": [
       { "name": "Git", "wingetId": "Git.Git", "check": "command:git" },
       { "name": "Visual Studio Build Tools (C++)", "wingetId": "Microsoft.VisualStudio.2022.BuildTools", "check": "vsbuildtools" },
       { "name": "Rust (rustup)", "wingetId": "Rustlang.Rustup", "check": "command:rustup" }
     ],
     "buildCommands": [
       "cargo build --release -p larp"
     ],
     "exe": "target\\release\\larp.exe",
     "launchArgs": "run \"{gameExe}\" --execute",
     "notes": "larp-amd, the AMD fork of larp.",
     "recommended": {}
   }
   ```
4. Note that when launching outside `Larp\bin\`, you must also point `LARP_SHADER_REPLACE`, `LARP_DLSS_PATH`, and `LARP_FSR_PATH` to the folders from the Larp runtime package.
