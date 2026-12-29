# Mods in Xiaohu Native — mod manager, hot load/unload, VISE plugins

This fork adds a real mod system to **Xiaohu Native** (the native engine of Xiaohu):

- **Opt-in mod loading at start** — nothing loads until you turn it on (`XIAOHU_NATIVE_MODS=1` or the in-game switch).
- **F1 → Mods tab** — see every installed mod, add one with a file picker, enable/disable for next start, **hot load / hot unload** plain mods, remove safely (moves to a `removed-<date>` folder, never deletes), open the mods folder.
- **Automatic VISE plugin handling** — a `.dll`/`.asi` that exports `vise_plugin_init` is detected when you add it, copied into `plugins\` together with its same-named files (e.g. `.ini`), and listed as a VISE plugin. VISE loads it on the next launch (VISE plugins cannot be hot loaded — the menu says so instead of pretending).

Everything is local, offline, and reversible. No game files are included or modified.

---

## 1. Where the mods live

The **Native folder** is the folder that contains `nxiaohu.exe` and `xiaohu_native.dll`.

- In a launcher install that is `<Xiaohu folder>\target\native\native\` (next to it, in `target\native\`, lives `xiaohu-native.exe`).
- In a custom install it is whichever folder holds `nxiaohu.exe`.

The mod manager uses these folders beside `nxiaohu.exe`:

| Folder / file | What it is |
| --- | --- |
| `mods\*.dll`, `mods\*.asi` | Plain mods. Loaded by Xiaohu Native at start and **hot loadable / hot unloadable** in game. |
| `mods\*.dll.off`, `mods\*.asi.off` | A plain mod disabled for the next start. |
| `mods\.enabled` | Marker written by the **Load mods at startup** switch. |
| `xinput1_4.dll` (beside `nxiaohu.exe`) | Proxy host (VISE and similar). Loaded first when mods are on. |
| `plugins\*.asi` (+ `.ini`, etc.) | VISE-managed plugins. **VISE** loads these itself at launch and calls `vise_plugin_init`. They are **not** hot loadable; enable/disable/remove takes effect after a restart. |
| `plugins\removed-<date>\`, `mods\removed-<date>\` | Where **Remove mod** moves files instead of deleting them. |

> `.dll`/`.asi` files inside `plugins\` that are part of VISE itself (`vise-*.asi`) are hidden from the Mods list.

---

## 2. Turn mods on

Mods are **off by default**. Turn them on in either way:

1. In game: **F1 → Mods → Load mods at startup → On**. The choice is kept in `mods\.enabled`.
2. Environment variable `XIAOHU_NATIVE_MODS=1` (set it before launching). `XIAOHU_NATIVE_MODS=0` forces mods off and overrides the in-game switch.

When on, at every start Xiaohu Native loads, in order:

1. `xinput1_4.dll` beside the program (if present),
2. every enabled top-level `mods\*.dll` and `mods\*.asi` (alphabetical, `.off` files skipped).

VISE plugins in `plugins\` are started by VISE itself, regardless of this switch.

---

## 3. Use the Mods tab

Open the in-game menu with **F1**, then switch tabs with **Q / E** (or controller bumpers) until **Mods**.

### Installed mods

Each row is one of:

- `xinput1_4.dll (proxy host)` — loaded first; hot unload is best effort.
- `name.dll` / `name.asi` — a plain mod in `mods\`: **Loaded** / **Enabled** / **Disabled**.
- `name.asi (VISE plugin)` — a plugin in `plugins\`: **Loaded** / **Enabled - restart** / **Disabled**.

Press **Enter** on a row to open its action list:

| Action | Plain mod | VISE plugin |
| --- | --- | --- |
| **Hot load now** | loads immediately, no restart | not offered (restart needed; VISE starts it) |
| **Hot unload now** | unloads immediately (best effort: a mod with running threads may need a restart) | not offered once loaded (a loaded DLL is locked until the game closes) |
| **Enable / Disable for next start** | renames `name.dll` ↔ `name.dll.off` | renames `name.asi` ↔ `name.asi.off` (VISE skips `.off`) |
| **Remove mod** | press Enter twice; moves the file to `mods\removed-<date>\` | press Enter twice; moves the plugin **and its same-named files** (e.g. `.ini`) to `plugins\removed-<date>\` |
| **Back** | closes the list | closes the list |

### Mod manager

| Row | What it does |
| --- | --- |
| **Add mod…** | Opens the native file picker (`.dll`, `.asi`). Plain mods are copied into `mods\`; VISE plugins (Iron Man etc.) are copied into `plugins\` **with their same-named files** such as the `.ini`. The note at the bottom tells you exactly where it went and whether to restart. |
| **Open mods folder** | Opens `mods\` in File Explorer. |
| **Load mods at startup** | On/off switch (writes `mods\.enabled`). Dimmed as *Fixed by XIAOHU_NATIVE_MODS* when the environment variable overrides it. |
| **Refresh list** | Re-reads the folders (the list also refreshes by itself while the tab is open). |

### Keys

Standard Xiaohu F1 menu keys: **arrows / stick** move, **Enter / A** selects, **Esc / B** back, **Q / E** change tab, **F1** opens/closes the menu.

---

## 4. Example: install Iron Man (VIronMan 0.3.0)

1. Unpack `VIronMan-0.3.0.zip` somewhere.
2. In game press **F1**, go to **Mods**, choose **Add mod…**, pick `plugins\VIronMan.asi` from the unpacked folder.
   - The manager detects the `vise_plugin_init` export, copies `VIronMan.asi` **and** `VIronMan.ini` into the Native folder's `plugins\`, and says: *Added VIronMan.asi to the plugins folder. Restart the game to load it.*
   - It now appears as `VIronMan.asi (VISE plugin)` — **Enabled - restart**.
3. **Restart the game.** VISE now loads `plugins\VIronMan.asi` and calls its init. In the logs you will see lines like `VIronMan: item: he is given the arc reactor: taken`.
4. In game: **hold Tab** (weapon wheel), select the **Arc Reactor** item in the weapons/items wheel (it sits with the binoculars), release Tab → the suit goes on.
5. Controls (defaults from `VIronMan.ini`):

| Action | Keyboard / Mouse | Controller |
| --- | --- | --- |
| Toggle suit | `N` | `L3` (changed from `L3+R3` to avoid the game's Focus) |
| Toggle flight | `F8` | `LB+RB` |
| Fly up / down | `Space` / `Ctrl` | Auto / `B` |
| Boost (double = overdrive, triple = supersonic) | `Shift` | Auto |
| Scanner | Middle Mouse | `R3` |
| Toggle HUD | `F7` | none |
| Aim / Fire | RMB / LMB | `LT` / `RT` |
| Weapon wheel | `Tab` | `LB` |
| Pick from wheel | `1`–`6` | Right Stick |
| Switch targets | `R` | `X` |

> **GTA 6 Focus (Dead Eye) = click both sticks `L3+R3`.** VIronMan's default controller `ToggleSuit` used the same combo, so both fired together. This guide sets `ToggleSuit = L3` in `plugins\VIronMan.ini`; the mod reloads its ini live (`VIronMan: controls changed: ToggleSuit L3 on the pad`). Edit that line to pick any other button (`DPadUp`, `View`, etc.).

Everything in `VIronMan.ini` (keys, flight speeds, invincibility, HUD) can be edited and applies while playing.

---

## 5. Install the DLL

### Fast path — prebuilt DLL (no build)

1. Download **`xiaohu_native.dll`** from the [`native-mods-v1` release](https://github.com/Neo664evr/xiaohu-launcher/releases/tag/native-mods-v1) (SHA-256 `4194a581d44d6164cf1f37e8cfd2a7643f9c25c21a946e1dfb2c790a10390d2b`, built from commit `314adef` on branch `native-mods-opt-in`, Xiaohu Native 4.1.0 base).
2. Find your Native folder (the one with `nxiaohu.exe`; in a launcher install `<Xiaohu folder>\target\native\native\`).
3. Back up the original `xiaohu_native.dll` (rename it to `xiaohu_native.dll.orig`), then copy the downloaded `xiaohu_native.dll` into that folder.
4. Start Xiaohu Native (the launcher re-prepares pipelines/shaders once because the DLL changed), press **F1**, go to **Mods**, turn on **Load mods at startup**, and use **Add mod…**.

### Build from source (Windows)

Tested toolchain: Windows 10/11 x64, Visual Studio C++ Build Tools + Windows SDK, Rust pinned by `rust-toolchain.toml` (`1.98.1`).

```powershell
git clone -b native-mods-opt-in https://github.com/Neo664evr/xiaohu-launcher.git
cd xiaohu-launcher

# 1) Open "x64 Native Tools Command Prompt for VS" (or call vcvars64.bat) so link.exe is on PATH.
# 2) Build the Native program DLL:
cd native
$env:CARGO_PROFILE_RELEASE_LTO = "off"     # same as the tested build: faster compile
$env:CARGO_PROFILE_RELEASE_DEBUG = "0"
$env:XIAOHU_NATIVE_BUILD = "4.1.0"
cargo build --locked --release --lib -p xiaohu-native-maker -j 8
# -> native\target\release\xiaohu_native.dll
```

Install it into your Xiaohu Native folder (back up the original first):

```powershell
$native = "<Xiaohu folder>\target\native\native"   # folder with nxiaohu.exe
Copy-Item "$native\xiaohu_native.dll" "$native\xiaohu_native.dll.orig" -ErrorAction SilentlyContinue
Copy-Item ".\target\release\xiaohu_native.dll" "$native\xiaohu_native.dll" -Force
```

The launcher sees the new DLL and re-prepares pipelines/shaders on the next start (first launch is slower, as with any engine update). Start Xiaohu Native, open **F1 → Mods**.

Building the Classic engine is unchanged from the main README: `cargo build --release --locked -p xiaohu`.

### What's in this fork

| File | Role |
| --- | --- |
| `native/crates/xiaohu-native-pc/src/mods.rs` | Backend: scan `mods\` + `plugins\`, opt-in marker/env, `LoadLibraryExW` / `FreeLibrary` for hot load/unload, PE export check `vise_plugin_init`, install (copies plugins + same-named companion files), enable/disable (`.off`), remove (moves to `removed-<date>` with companions). |
| `native/crates/xiaohu-native-pc/src/start.rs` | Calls `mods::load_at_start()` before the game begins. |
| `native/crates/xiaohu-native-pc/src/panels/f1/mods.rs` | F1 Mods tab UI glue: action list, About text, Add mod file picker, notes. |
| `native/crates/xiaohu-native-pc/src/panels/f1/look.rs` | Rows/actions for the Mods tab in the native menu layout. |
| `native/crates/xiaohu-native-pc/src/panels/f1/tools.rs`, `menu.rs`, `icons.rs`, `base/ready.rs`, `mod.rs` | Tab/list registration and picker polling. |
| `native/locales/en.json` | English strings for the tab. |

### How loading works

1. **Start:** `start.rs` → `mods::load_at_start()` runs only when `XIAOHU_NATIVE_MODS=1` or `mods\.enabled` exists (`XIAOHU_NATIVE_MODS=0` wins over the marker). It loads `xinput1_4.dll` then each enabled plain `mods\*.dll|*.asi`. VISE plugins in `plugins\` are skipped by this loader — VISE handles them.
2. **Hot load:** `mods::load(id)` → `LoadLibraryExW` with the DLL's own folder in the search path; handle stored for unload. If the file is a VISE plugin sitting in `mods\`, it is refused with a message telling you it belongs in `plugins\`.
3. **Hot unload:** `mods::unload(id)` → `FreeLibrary`. Best effort; a mod with live threads/hooks may need a restart.
4. **Add mod…:** checks the PE export table for `vise_plugin_init` (reads headers only) → plain mod goes to `mods\`, VISE plugin goes to `plugins\` with every same-stem file from the source folder (e.g. `VIronMan.ini`).
5. **Remove:** renames into a dated `removed-<date>` folder in the same directory; for plugins it moves same-stem companions too.

### Checking logs

`native.log` (in the Native session/logs folder):

```
... mods: loaded xinput1_4.dll
... mods: loaded mods/rvcamp.dll
... mods: added mods/foo.dll from C:\path\to\foo.dll (mod)
... mods: added VIronMan.asi from C:\GTA6\Mods\vironman\extract\plugins\VIronMan.asi (VISE plugin)
... mods: unloaded rvcamp.dll
... mods: removed plugins/ViseTest.asi -> ...\plugins\removed-20261229\ViseTest.asi
```

`vise.log` (in the Native folder) shows plugin starts: `VIronMan: settings read ...`, `VIronMan: item: he is given the arc reactor: taken`, etc.

---

## 6. Safety & limitations

- Mods are other people's code running inside your game. Only install mods you trust; play story mode; keep backups of your saves.
- **Plain mods** can be hot loaded/unloaded without restart (best effort).
- **VISE plugins cannot be hot loaded/unloaded.** VISE initializes them once at process start; the Mods tab makes this explicit and requires a restart. A loaded plugin is locked by Windows until the game exits, so disable/remove it after closing the game or restarting.
- The loader only reads the program's own folder (`xinput1_4.dll`, `mods\`, `plugins\`); nothing is downloaded.
- Nothing in this repo includes game files, assets, or proprietary SDKs.
- If a VISE plugin was manually dropped in `mods\`, the startup loader refuses to start and logs which file to move to `plugins\`.

---

## 7. Performance notes

- **The mod manager itself is idle during gameplay.** It adds no render hook and no per-frame work while the F1 menu is closed. The `mods\` and `plugins\` folders are only scanned when the menu view is built (while F1 is open) and when you press a menu action.
- **Loaded mods cost what they cost.** Plain mods run their own hooks; VISE plugins run every tick (for example VIronMan draws and animates the suit every frame and logs `perf hitch` lines during suit transitions). If FPS drops, use the **Mods** tab to hot-unload plain mods or disable plugins for the next start to isolate the cause.
- **First start after replacing `xiaohu_native.dll` is slower.** The launcher rebuilds its prepared shaders/pipelines because the DLL changed; later starts reuse the cache.
- **Not a controlled benchmark.** Frame rate varies with area, weather, traffic, frame generation settings and which mods are loaded. We have not published an A/B FPS comparison against the unmodified `xiaohu_native.dll`; treat FPS reports as "with these mods on this PC", not a property of the Mods tab.

## 8. For AI agents

See [`AGENTS.md`](AGENTS.md) for a short, copy-pasteable task sheet (clone → build → install DLL → add mods → verify via logs).