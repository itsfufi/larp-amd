# larp-amd

larp is a compatibility layer that runs Xbox Series titles natively on Windows, from files you supply. **larp-amd** is a fork of it that runs well on **AMD Radeon** cards (RX 6000, RX 7000, RX 9000), and it works on NVIDIA and Intel too.

**This repository contains no game files, code or assets.** You supply your own. larp-amd is not affiliated with or endorsed by any game developer or publisher.

> **This is an unofficial community fork of [iceboerg00/larp-amd](https://github.com/iceboerg00/larp-amd).** It packages the pull requests still open upstream, and fixes from [LarpCity](https://github.com/larpcity/larp), into ready-to-run builds for **AMD Radeon** cards. It is not made or endorsed by the larp-amd maintainers. For the official builds, go to [upstream's releases](https://github.com/iceboerg00/larp-amd/releases/latest).

## Builds of this fork

| Build | What is in it | Status | Download |
|---|---|---|---|
| **Community 4.6.1** | Official larp-amd 4.6.1 + **73** of the 130 pull requests open upstream on 11 Dec 2026 | Compiles; unit tests pass; **not tested in game** | [community-4.6.1-2026.12.11](https://github.com/itsfufi/larp-amd/releases/tag/community-4.6.1-2026.12.11) |
| **Community 4.6.1 Alpha 1** | Community 4.6.1 + **197** fixes and optimizations cherry-picked from LarpCity `main`, chosen for **AMD** cards | Alpha, for testing; **not tested in game** | [community-4.6.1-alpha1](https://github.com/itsfufi/larp-amd/releases/tag/community-4.6.1-alpha1) |

The release notes list every pull request and commit that went in, the ones left out, and why. If a build misbehaves, compare it with the official 4.6.1. Do not report problems with these builds on the upstream repository.

**Branches:** `main` is upstream's code, unchanged except for this README. `community-build` is the community build's source and `alpha` is the alpha's.

**How the builds are made:**
- Before merging, every pull request's diff was checked for malicious code: downloads, network calls, PowerShell/`iex`/`irm`, process launches, registry and Defender changes, DLL loading and binary files. New dependencies were downloaded and read.
- Two pull requests were excluded:
  - [#332](https://github.com/iceboerg00/larp-amd/pull/332) ships prebuilt DLLs and scripts.
  - [#974](https://github.com/iceboerg00/larp-amd/pull/974) replaces the fork wholesale and adds Windows Defender exclusions.
- `larp.exe` is cross-compiled on Linux (`x86_64-pc-windows-msvc`, see below).
- The rest of the zip (launcher, DLLs, scripts) is the official 4.6.1 package, unchanged except for [#904](https://github.com/iceboerg00/larp-amd/pull/904) in `bin\launcher.ps1`.

**[⬇ Download the community build](https://github.com/itsfufi/larp-amd/releases/tag/community-4.6.1-2026.12.11)** — one zip, ready to run. Same install steps as the official release (below).

---

## Quick start

1. **Unpack** the zip into a new, empty folder. Updating? Use a new folder too and copy your old `data\` folder into it (your saves and settings).
2. **Open `launcher.cmd`.**
3. On the **Start** tab: **Browse...** to the folder with your files, then press **"Use the recommended settings for this PC"**.
4. Press **Start game**.

The first start builds the shaders for your card once. That takes 10–30 minutes, and the panel at the top counts it; nothing is frozen. Later starts take seconds.

While running: **F10** opens the graphics settings (the same as the launcher's Graphics tab), **F9** shows the frame rate and memory use.

| Your card | Console the launcher picks |
|---|---|
| 12 GB or more | Xbox Series X: the full picture |
| 8–10 GB | Xbox Series S: lower detail, textures one level down |

Laptops and PCs with a CPU's built-in graphics: in **Windows Settings → System → Display → Graphics**, set `bin\larp.exe` to **High performance**.

---

## The launcher

| Tab | What is there |
|---|---|
| **Start** | Folder with your files, recommended settings for your PC, console, language |
| **Graphics** | Resolution (ultrawide included), display, frame-rate cap, upscaler, frame generation, low latency, detail |
| **Controls** | Mouse and keyboard, button prompts (key caps, PlayStation, Xbox), your keys |
| **Problems** | One fix per symptom, expert settings apart, one button back to the defaults |

Every setting says what it does under it. Options that do nothing on your card are hidden.

**Frame generation:** Intel XeSS 2x by default, on every card. FSR 2x is one pick away and is then paced by AMD's own swap chain.

---

## Something goes wrong?

| Symptom | What to do |
|---|---|
| Crash while the shaders are built (RX 9000, `amdxc64.dll`) | Fixed in 4.6. Using an older build? Set **Problems → Shader wave width → 32**. |
| Crash right after the shaders, or later: `exit -2005270523` (the graphics card lost) | Keep **Problems → GPU crash data** on: larp learns from the crash and the next start avoids it. Still happening? Send the logs. |
| Short stutters while driving | **Problems → Pipeline wait → 8 ms** |
| Map or pause menu stays blue (8 GB cards) | Fixed in 4.6; else set `stream_budget = default` in `options.ini` |
| FSR frame generation stutters, flickers or shows black frames | **Problems → Frame generation pacing → larp**, and turn off AMD Adrenalin's global Anti-Lag for larp |
| "memory allocation of ... bytes failed" | Set Windows' page file to "System managed" (larp needs about 11 GB) |
| RX 5000, Vega or GTX 10 cards | Not supported: mesh shaders are needed (RX 6000 / RTX 2000 or newer) |

**Reporting a bug:** in the launcher press **"Zip logs for a report"** (your Windows user name is taken out) and attach the zip to an [issue](https://github.com/iceboerg00/larp-amd/issues) upstream, with your card, driver version, CPU, RAM and the console you play as. That is for the **official** builds only: first check that the problem also happens with the official 4.6.1.

> ⚠️ **Never run commands or scripts posted in issue comments**, especially lines with `iex`, `irm` or `powershell`. Bot accounts post malware here disguised as fixes. Real fixes come in a release.

---

## Building from source

Windows 10/11 x64, Rust (`rust-toolchain.toml` picks the version), Visual Studio 2022 C++ build tools and the Windows SDK (`dxc.exe`).

```powershell
cargo build --release -p larp
```

Copy `target\release\larp.exe` into the `bin\` folder of a release package.

**From Linux (how this fork's builds are made):** Rust 1.98.1 with the `x86_64-pc-windows-msvc` target, [cargo-xwin](https://github.com/rust-cross/cargo-xwin) (it fetches the MSVC CRT and Windows SDK headers), clang/lld 19 (the MSVC STL needs clang 19 or newer; make `clang-cl` point at it), and the Linux `dxc` from [DirectXShaderCompiler releases](https://github.com/microsoft/DirectXShaderCompiler/releases):

```sh
export DXC=/path/to/dxc/bin/dxc LD_LIBRARY_PATH=/path/to/dxc/lib
cargo xwin build --release -p larp --target x86_64-pc-windows-msvc --xwin-arch x86_64
```

The exe is `target/x86_64-pc-windows-msvc/release/larp.exe`. The compiled shader replacements are in `target/shader-replace/` and go into `bin\shader-replace\`. Every `LARP_*` switch is listed in [docs/environment-variables.md](docs/environment-variables.md).

---

## Credits and license

- **[larp](https://github.com/larpcity/larp)** and the **[gamingwithhomie/larp](https://github.com/gamingwithhomie/larp)** fork this one builds on, with their contributors.
- **[VIctory](https://github.com/Marvisak/VIctory)** by Marvisak and contributors, the base of larp.
- **[Darner](https://github.com/tyr0nsur/Darner)** (DualSense, button prompts, mouse camera) and **MrEikka/jaxe** (RX 6000 fixes).
- The larp-amd maintainers, the authors of the pull requests merged into this fork's builds, and the LarpCity contributors whose commits are in the alpha: each release's notes name them.
- Everyone whose pull requests are in larp-amd: see the [contributors](https://github.com/iceboerg00/larp-amd/graphs/contributors) and each release's notes.

Licensed under **GPL-3.0-or-later**. See [LICENSE](LICENSE).
