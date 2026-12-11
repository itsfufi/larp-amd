# Frequently Asked Questions

Answers to the most common questions from GitHub Issues.

---

### 1. Why is `larp`'s RAM usage (~10 GB) and FPS so much better than earlier builds? How does it handle UMA?
Console titles expect a 16 GB **Unified Memory Architecture (UMA)** where CPU and GPU share the same physical RAM. Earlier layers spent heavy CPU/PCIe time comparing, guarding, and mirroring memory pages every frame. `larp` avoids that overhead in four ways:
1. **Direct Graphics Heap Feed (`heapfeed.rs`):** Feeds the title's graphics heap into a single GPU buffer over the async copy queue at title announcements — no page guards, no byte-by-byte CPU diffing, and no readbacks.
2. **D3D12 Tiled / Reserved Resources (`sparse.rs`):** Ray-tracing acceleration structures (BVH), triangle position pools, and streamed geometry use hardware tiled resources (`Tier 2+`), mapping physical VRAM tiles only where used.
3. **Pooled Placed Textures (`texheap.rs`):** Cuts textures from 64 MB `D3D12MemAlloc` heaps within your GPU's VRAM budget.
4. **Disk-Backed PSO Release (`pipeline/make.rs`):** Unasked graphics pipelines are compiled once to disk blobs and immediately freed from host RAM — saving **~11.7 GB of system RAM** compared to keeping all ~95,000 PSOs resident.

---

### 2. Is Ray Tracing on by default? What resolution does Series S vs Series X run at?
- **Ray Tracing:** **Yes.** Hardware Ray Tracing (DXR `Tier 1.1+` via `bvh.rs` / `rt.rs`) is **enabled automatically** whenever your GPU supports it.
- **Resolution:**
  - **Series S** outputs a `1920x1080` picture (upscaled via DLSS or FSR from internal render scale, e.g. 720p at Quality or 540p at Performance).
  - **Series X** outputs a `3840x2160` (4K) picture (upscaled via DLSS or FSR from internal render scale, e.g. 1440p at Quality or 1080p at Performance).
  - When you press **`Alt + Enter`** for Borderless Fullscreen, the window stretches cleanly to fill your monitor.
- The launcher's **Start** tab picks Series X on 12 GB+ cards and Series S on 8–10 GB cards when you press "Use the recommended settings for this PC".

---

### 3. How do I go Fullscreen?
- Press **`Alt + Enter`** at any time in-game to toggle Borderless Fullscreen.
- Or set `LARP_DISPLAY_MODE=borderless` as an environment variable to start in Borderless Fullscreen automatically.

---

### 4. I don't see `launcher.cmd`!
Two possibilities:
1. **Windows hides file extensions by default:** Look for a file named **`launcher`** (with a gear/command icon) in your larp-amd folder.
2. **You downloaded only the GitHub source ZIP or standalone `larp.exe`:** GitHub only hosts the open-source `larp` source code. You must download the full release package from [Releases](https://github.com/iceboerg00/larp-amd/releases/latest) (which includes `launcher.cmd`, `options.ini`, `bin\dlss\`, `bin\fsr\`, and `bin\shader-replace\`), then place any updated `larp.exe` inside `bin\`.

---

### 5. Do I still need NVIDIA Profile Inspector? Why did Profile Inspector not stop my crashes?
- **With larp-amd:** **No** — just run `& "C:\path\to\larp-amd\bin\larp.exe" nv-profile --mb 2048` (or `1024` on 8 GB GPUs) once from an **Administrator PowerShell**.
- **Why manual Profile Inspector failed for many people:** Early guides copied from older builds told users to add `victory.exe` in step 10 instead of **`larp.exe`**. Because the executable is named **`larp.exe`**, adding `victory.exe` leaves `larp.exe` at the default 512 MiB heap (the startup `[advisor]` warns you if `larp.exe` is still at 512 MiB).
- **Manual NVIDIA Profile Inspector steps (if needed):**
  1. Open `nvidiaProfileInspector.exe`, click **Create new profile** (sun/star icon), name it `larp`.
  2. Enable the **Show unknown settings** filter icon (top bar) so hidden driver hex keys appear.
  3. Find **`0x001ABC0F`** and set it to **`0x80000000`** (2 GB, for 12 GB+ GPUs) or **`0x40000000`** (1 GB, for 8–10 GB GPUs).
  4. Click **Add application to current profile** and select **`bin\larp.exe`** *(NOT `victory.exe`!)*.
  5. Click **Apply changes** (top right).

---

### 6. Why does my game crash after 5–10 minutes on an 8 GB GPU, or have random frame drops while driving?
- **Crashes after 5–10 minutes:**
  1. Verify the NVIDIA shader heap is applied to **`larp.exe`** (`& "C:\path\to\larp-amd\bin\larp.exe" nv-profile` should say `1024 MiB` or `2048 MiB`, not `512 MiB`).
  2. Open `options.ini` and set **`stream_budget = 2000`** (or `2200`) so streamed textures don't exceed 8 GB VRAM as you drive across the map.
  3. Press **`F10`** in-game and set **Texture Detail** to **`-1`** if VRAM still hits 100%.
  4. On 16 GB RAM PCs, make sure your Windows **Pagefile (Virtual Memory)** is enabled on an SSD (System Managed or 16–32 GB).
- **Stutters / frame drops in new areas:**
  - Ensure the game and larp-amd's `cache` folder are on an **NVMe SSD** (not an HDD).
  - After updating GPU drivers, delete the `cache` folder once so pipelines rebuild cleanly for the new driver.
  - Ensure the game and `Larp\cache` are on an **NVMe SSD** (not an HDD).
  - After updating GPU drivers there is no need to delete `Larp\cache`: pipelines made by another driver are refused and rebuilt by themselves, while deleting the folder recompiles everything.

---

### 7. Copying saves crashed the game or started a new game from scratch!
- **Started from scratch:** You must copy **both** `saves\` **and** `storage\` into `data\7952987A\` (so you have `data\7952987A\saves\` and `data\7952987A\storage\`), with no extra nested folder.
- **Crashed on launch after copying:** Do **NOT** copy `settings.ini` or `temp\` from Darner/VIctory — only copy the **`saves`** and **`storage`** folders. Delete `data\7952987A\settings.ini` if you accidentally copied another port's settings file.

---

### 8. Does `larp-amd` work with both repack and raw files?
Yes — once unpacked, both contain the same Xbox Series title executable and `.rpf` files. Just make sure `<game_dir>\data\ttdb\graphics\ttdb_graphics.ttpf` (`34,411,776` bytes) is present and intact (if you paused/resumed your torrent, run a **Force Recheck** in your torrent client).

---

### 9. Where did the source code come from, and what if I don't trust prebuilt `.exe` files?
- larp-amd is a fork of [gamingwithhomie/larp](https://github.com/gamingwithhomie/larp) optimized for AMD Radeon GPUs (also works on NVIDIA and Intel).
- The original source (`GPL-3.0-or-later`) was published by CNF.
- Every single line added in larp-amd is public and auditable via GitHub commit diffs. If you never run prebuilt `.exe` binaries from the internet (good security practice), install Rust + Visual Studio C++ Build Tools + Windows SDK and run `cargo build --release -p larp` yourself.
- The original `src.zip` (`commit 1c2a608`, `GPL-3.0-or-later`) was published by CNF in Fluxer announcements.
- The upstream [`stock-original`](https://github.com/larpcity/larp/tree/stock-original) branch is the **exact, unmodified** source archive.
- Every single line added in our Enhanced Fork (`main`) is public and auditable via GitHub commit diffs. If you never run prebuilt `.exe` binaries from the internet (good security practice!), simply install Rust + Visual Studio C++ Build Tools + Windows SDK and run `cargo build --release -p larp` yourself.
