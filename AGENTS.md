# AGENTS.md — task sheet for AI agents

This repository is the **Xiaohu Launcher** fork carrying the **Xiaohu Native mod manager**.
Branch: `native-mods-opt-in` (see [MODS.md](MODS.md) for the full human guide).

If a user asks you to "set up the mod manager / add mods / make Iron Man work", follow this sheet.

## 1. What you are installing

- A rebuilt `xiaohu_native.dll` for **Xiaohu Native** (Windows x64, Xiaohu 4.1.0 base).
- It adds: opt-in mod loading + the **F1 → Mods** tab.
- Nothing loads unless the user turns on **Load mods at startup** (marker `mods\.enabled`) or launches with `XIAOHU_NATIVE_MODS=1`. `XIAOHU_NATIVE_MODS=0` overrides the marker.

**Native folder** = folder containing `nxiaohu.exe` and `xiaohu_native.dll`.
- Launcher install: `<Xiaohu folder>\target\native\native\`
- Custom/portable install: the folder with `nxiaohu.exe`
- `mods\` and `plugins\` are created beside `nxiaohu.exe`.

## 2. Build (Windows)

Prereqs: Windows 10/11 x64, Visual Studio C++ Build Tools + Windows SDK (`link.exe` on PATH — use "x64 Native Tools Command Prompt for VS"), Rust toolchain from `rust-toolchain.toml` (1.98.1).

```powershell
git clone -b native-mods-opt-in https://github.com/Neo664evr/xiaohu-launcher.git
cd xiaohu-launcher\native
$env:CARGO_PROFILE_RELEASE_LTO = "off"
$env:CARGO_PROFILE_RELEASE_DEBUG = "0"
$env:XIAOHU_NATIVE_BUILD = "4.1.0"
cargo build --locked --release --lib -p xiaohu-native-maker -j 8
# output: native\target\release\xiaohu_native.dll
```

Prebuilt fast path: download `xiaohu_native.dll` from https://github.com/Neo664evr/xiaohu-launcher/releases/tag/native-mods-v1 (SHA-256 `4194a581d44d6164cf1f37e8cfd2a7643f9c25c21a946e1dfb2c790a10390d2b`) and skip to step 3 (Install into the Native folder).

Install into the Native folder — always back up first:

```powershell
$native = "<Native folder>"
Copy-Item "$native\xiaohu_native.dll" "$native\xiaohu_native.dll.orig" -Force -ErrorAction SilentlyContinue
Copy-Item ".\target\release\xiaohu_native.dll" "$native\xiaohu_native.dll" -Force
```

First start after replacing the DLL re-prepares shaders/pipelines; it is slower and normal.

## 3. Enable mods

- In game: **F1 → Mods → Load mods at startup → On** (writes `mods\.enabled`), or
- set `XIAOHU_NATIVE_MODS=1` in the launch environment before starting the game
  (a launcher script that sets this fixes the switch: row is dimmed "Fixed by XIAOHU_NATIVE_MODS").

## 4. Add mods

### Via the menu (preferred)
**F1 → Mods → Add mod…** → pick the `.dll` / `.asi`. The manager decides where it goes.

### Manually (same result)
Classify the file: does it export `vise_plugin_init`? (VISE plugin). If yes → **VISE plugin**, else **plain mod**.

| Mod type | Destination | To activate |
| --- | --- | --- |
| Plain `.dll` / `.asi` (e.g. `rvcamp.dll`) | `mods\<name>` | already loadable: **Enter → Hot load now** in F1 → Mods (no restart), or restart with mods on |
| VISE plugin `.asi` exporting `vise_plugin_init` (e.g. `VIronMan.asi`, `EnhancedGore.asi`) | `plugins\<name>` + its same-named files (e.g. `VIronMan.ini`) | **restart the game** — VISE starts plugins at launch; never hot-loadable |

- Plain mod disable/enable = rename `name.dll` ↔ `name.dll.off` in `mods\`.
- VISE plugin disable/enable = rename `name.asi` ↔ `name.asi.off` in `plugins\` (must not be loaded; a loaded DLL is file-locked).
- Remove = move file (and same-stem companions) into `removed-<date>\` in the same directory. Never hard-delete user files.
- Never put a VISE plugin in `mods\`: the loader refuses to start the game and logs that it must be in `plugins\`.

### Iron Man example (VIronMan 0.3.0)
1. Copy `VIronMan.asi` + `VIronMan.ini` from the unpacked zip's `plugins\` into `<Native folder>\plugins\`.
2. In `plugins\VIronMan.ini` set `[Controls - Controller] ToggleSuit = L3` (default `L3+R3` collides with GTA 6 Focus / Dead Eye).
3. Restart the game with mods on.
4. In game: hold **Tab** → weapon wheel → select **Arc Reactor** (items slot, with binoculars) → release Tab → suit on. Keyboard: **N** suit, **F8** flight, **Shift** boost, **Space/Ctrl** up/down, **Middle Mouse** scanner, **F7** HUD.

## 5. Verify (do not claim success without these)

- `native.log` (session log or `logs\native.log`):
  - `mods: loaded xinput1_4.dll`
  - `mods: loaded mods/<name>` (plain mods at start)
  - `mods: loaded mods/<name>` / `mods: unloaded <name>` (after Hot load / Hot unload)
  - `mods: added <dest> from <src> (mod|VISE plugin)`
  - `mods: removed plugins/<name> -> ...\plugins\removed-<date>\<name>`
  - startup error line: `... is a VISE plugin: it loads at startup from the plugins folder, not with Hot load - restart the game`
- `vise.log` (in the Native folder) for VISE plugins: e.g. `VIronMan: settings read ...`, `VIronMan: item: he is given the arc reactor: taken`.
- Live UI: F1 → Q/E to **Mods** — `Installed mods` lists `xinput1_4.dll (proxy host)`, plain mods, and `... (VISE plugin)` rows with `Loaded` / `Enabled - restart`; Mod manager rows `Add mod...`, `Open mods folder`, `Load mods at startup`, `Refresh list`.
- For a VISE plugin row while loaded, the action list contains only **Back** (can't unload/disable while in memory).
- Test hot load/unload on a plain mod (e.g. `rvcamp.dll`): Enter → Hot unload now → log `mods: unloaded ...`; Enter → Hot load now → log `mods: loaded ...`.

## 6. Code map

- `native/crates/xiaohu-native-pc/src/mods.rs` — backend (scan, PE export check, load/unload, install, enable/disable, remove, startup).
- `native/crates/xiaohu-native-pc/src/panels/f1/mods.rs` — F1 tab UI (actions, picker, notes).
- `native/crates/xiaohu-native-pc/src/panels/f1/look.rs` — rows/actions wiring; `tools.rs`, `menu.rs`, `icons.rs`, `base/ready.rs`, `mod.rs` — registration/polling.
- `native/crates/xiaohu-native-pc/src/start.rs` — calls `mods::load_at_start()`.
- `native/locales/en.json` — strings (`look.mods.*`).

## 7. Safety rules for agents

- Back up `xiaohu_native.dll` (and any mod files you move) before changes. Never delete user saves, mods, or game files.
- Do not redistribute game files, saves, or proprietary DLLs.
- Do not push to upstream or open PRs/DMs on the user's behalf unless explicitly asked.
- **Privacy checklist before any public push, PR, release, or asset upload:**
  - Commit identity: author and committer must be the public handle (`Neo664evr <marqohh@users.noreply.github.com>`), never a local name, machine hostname, or personal email. Check `git log --format='%an <%ae> | %cn <%ce>'`.
  - Tracked files and docs: no local usernames, home paths, hostnames, custom folder names (e.g. `C:\Users\<name>`, `C:\xh\...`), tokens, or personal notes. Genericize example paths.
  - Binaries: run `strings` and grep for `C:\Users\`, usernames, `/Users/`, hostnames; build with `RUSTFLAGS="--remap-path-prefix=C:\Users\<user>=cargo --remap-path-prefix=<workspace>=source"` (or equivalent) so panic/assert paths are neutral.
  - Release notes, PR body and assets: same checks; no personal details beyond what the user chose to share publicly.