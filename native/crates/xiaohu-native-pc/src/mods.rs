//! Mods for Xiaohu Native: files in `mods\` beside the program and the `xinput1_4.dll` proxy
//! beside it. The start loader and the F1 menu's Mods tab (`panels::f1::mods`) both go through here.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// The proxy beside the program (the entry point VISE and similar mod hosts use).
pub const PROXY: &str = "xinput1_4.dll";
/// The marker in `mods\` that the menu's startup switch writes.
const MARKER: &str = ".enabled";

/// A mod that is installed: the proxy, or a `.dll`/`.asi` file in `mods\` (disabled: `.off` added).
#[derive(Clone, Debug)]
pub struct Entry {
    /// Stable across enable and disable: the proxy's name, or the mod's file name without `.off`.
    pub id: String,
    /// The file name on disk (a disabled mod ends in `.off`).
    pub file_name: String,
    pub path: PathBuf,
    pub proxy: bool,
    /// A VISE-managed plugin from `plugins\`: VISE loads it at startup and it cannot be hot loaded or unloaded.
    pub plugin: bool,
    /// Enabled for the next start (the proxy is always enabled).
    pub enabled: bool,
    /// Loaded in this process (by the start loader or a hot load).
    pub loaded: bool,
}

/// Handles of the modules loaded here, by id: kept so a hot unload can free them.
static LOADED: Mutex<Vec<(String, usize)>> = Mutex::new(Vec::new());

fn loaded_list() -> Vec<(String, usize)> {
    LOADED.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// The folder of the program (`nxiaohu.exe`): the proxy and `mods\` are beside it.
pub fn exe_dir() -> Option<PathBuf> {
    std::env::current_exe().ok().and_then(|exe| Some(exe.parent()?.to_owned()))
}

/// The folder the mods live in.
pub fn mods_dir() -> Option<PathBuf> {
    exe_dir().map(|dir| dir.join("mods"))
}

/// The folder the VISE-managed plugins live in.
pub fn plugins_dir() -> Option<PathBuf> {
    exe_dir().map(|dir| dir.join("plugins"))
}

/// The environment variable that forces startup loading on (`1`) or off (`0`).
fn env_switch() -> Option<bool> {
    match std::env::var("XIAOHU_NATIVE_MODS").ok().as_deref().map(str::trim) {
        Some("1") => Some(true),
        Some("0") => Some(false),
        _ => None,
    }
}

/// The variable that fixes the startup switch, when one does.
pub fn startup_fixed() -> Option<&'static str> {
    env_switch().map(|_| "XIAOHU_NATIVE_MODS")
}

/// Whether mods load at startup: `XIAOHU_NATIVE_MODS=1` (or `0` for off), else the menu's switch.
pub fn startup_on() -> bool {
    if let Some(on) = env_switch() {
        return on;
    }
    mods_dir().is_some_and(|dir| dir.join(MARKER).is_file())
}

/// The menu's startup switch (kept as a marker in `mods\`).
pub fn set_startup(on: bool) -> Result<(), String> {
    let dir = mods_dir().ok_or_else(|| "the program does not know where it is".to_owned())?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let marker = dir.join(MARKER);
    if on {
        std::fs::write(&marker, b"1").map_err(|e| format!("{}: {e}", marker.display()))
    } else if marker.is_file() {
        std::fs::remove_file(&marker).map_err(|e| format!("{}: {e}", marker.display()))
    } else {
        Ok(())
    }
}

/// Every installed mod: the proxy first, then `mods\` by name, then `plugins\` by name.
pub fn entries() -> Vec<Entry> {
    let loaded = loaded_list();
    let is_loaded = |id: &str| loaded.iter().any(|(name, _)| name == id);
    let mut out = Vec::new();
    let Some(root) = exe_dir() else { return out };
    let proxy = root.join(PROXY);
    if proxy.is_file() {
        out.push(Entry {
            id: PROXY.to_owned(),
            file_name: PROXY.to_owned(),
            path: proxy,
            proxy: true,
            plugin: false,
            enabled: true,
            loaded: is_loaded(PROXY),
        });
    }
    for (dir, plugin) in [(root.join("mods"), false), (root.join("plugins"), true)] {
        let mut found = Vec::new();
        if let Ok(files) = std::fs::read_dir(&dir) {
            for file in files.flatten() {
                let path = file.path();
                if !path.is_file() {
                    continue;
                }
                let Some(file_name) = path.file_name().and_then(|name| name.to_str()).map(str::to_owned) else { continue };
                let lower = file_name.to_ascii_lowercase();
                // VISE's own plugins stay out of the list.
                if plugin && lower.starts_with("vise-") {
                    continue;
                }
                let (id, enabled) = if lower.ends_with(".dll") || lower.ends_with(".asi") {
                    (file_name.clone(), true)
                } else if lower.ends_with(".dll.off") || lower.ends_with(".asi.off") {
                    (file_name[..file_name.len() - 4].to_owned(), false)
                } else {
                    continue;
                };
                let loaded = if plugin { module_loaded(&id) } else { is_loaded(&id) };
                found.push(Entry { loaded, id, file_name, path, proxy: false, plugin, enabled });
            }
        }
        found.sort_by(|a, b| {
            b.enabled
                .cmp(&a.enabled)
                .then_with(|| a.id.to_ascii_lowercase().cmp(&b.id.to_ascii_lowercase()))
                .then_with(|| a.id.cmp(&b.id))
        });
        for entry in found {
            if out.iter().any(|known| known.id == entry.id) {
                continue;
            }
            out.push(entry);
        }
    }
    out
}

/// Whether a module with this file name is loaded in this process (VISE loads `plugins\` itself).
fn module_loaded(file_name: &str) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
        let wide: Vec<u16> = std::ffi::OsStr::new(file_name).encode_wide().chain(Some(0)).collect();
        // SAFETY: plain query; the handle is not freed.
        !unsafe { GetModuleHandleW(wide.as_ptr()) }.is_null()
    }
    #[cfg(not(windows))]
    {
        let _ = file_name;
        false
    }
}

/// The installed mod with this id, if it is still there.
pub fn find(id: &str) -> Option<Entry> {
    entries().into_iter().find(|entry| entry.id == id)
}

/// The name the loader logs: relative to the program's folder.
fn relative_name(entry: &Entry) -> String {
    if entry.proxy {
        PROXY.to_owned()
    } else if entry.plugin {
        format!("plugins/{}", entry.file_name)
    } else {
        format!("mods/{}", entry.file_name)
    }
}

/// Loads the proxy and every enabled mod, when loading at startup is on.
pub fn load_at_start() -> Result<(), String> {
    if !startup_on() {
        return Ok(());
    }
    let root = exe_dir().ok_or_else(|| "mods: the program does not know where it is".to_owned())?;
    for entry in entries() {
        // VISE plugins in `plugins\` are loaded by VISE itself; this loader leaves them alone.
        if !entry.enabled || entry.plugin {
            continue;
        }
        load_entry(&entry, &root)?;
    }
    Ok(())
}

fn load_entry(entry: &Entry, root: &Path) -> Result<(), String> {
    if entry.plugin {
        return Err(format!(
            "{} is a VISE plugin: it loads at startup from the plugins folder, not with Hot load - restart the game",
            relative_name(entry)
        ));
    }
    if is_vise_plugin(&entry.path) {
        return Err(format!(
            "{} is a VISE plugin: it loads at startup from the plugins folder, not with Hot load - add it again to move it there, then restart the game",
            relative_name(entry)
        ));
    }
    if loaded_list().iter().any(|(id, _)| id == &entry.id) {
        return Ok(());
    }
    load_path(&entry.id, &entry.path, root).map_err(|why| format!("mods {}: {why}", relative_name(entry)))?;
    tracing::info!("mods: loaded {}", relative_name(entry));
    Ok(())
}

/// Hot-loads one installed, enabled mod by id (or the proxy).
pub fn load(id: &str) -> Result<(), String> {
    let entry = find(id).ok_or_else(|| format!("mods: {id} is not in the mods folder"))?;
    if entry.loaded {
        return Ok(());
    }
    if !entry.enabled {
        return Err(format!("mods: {id} is disabled"));
    }
    let root = exe_dir().ok_or_else(|| "mods: the program does not know where it is".to_owned())?;
    load_entry(&entry, &root)
}

/// Hot-unloads a loaded mod (best effort: a mod that keeps threads may not like it).
pub fn unload(id: &str) -> Result<(), String> {
    if find(id).is_some_and(|entry| entry.plugin) {
        return Err(format!("mods: {id} is a VISE plugin: it stays loaded until the game restarts"));
    }
    let handle = {
        let mut loaded = LOADED.lock().unwrap_or_else(|e| e.into_inner());
        loaded.iter().position(|(name, _)| name == id).map(|at| loaded.remove(at).1)
    };
    let Some(handle) = handle else {
        return Err(format!("mods: {id} is not loaded"));
    };
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::{FreeLibrary, HMODULE};
        // SAFETY: the handle came from LoadLibraryExW here and is freed once.
        if unsafe { FreeLibrary(handle as HMODULE) } == 0 {
            let why = std::io::Error::last_os_error().to_string();
            LOADED.lock().unwrap_or_else(|e| e.into_inner()).push((id.to_owned(), handle));
            return Err(format!("mods: {id}: {why}"));
        }
    }
    #[cfg(not(windows))]
    {
        let _ = handle;
        return Err("mods are only supported on Windows".to_owned());
    }
    tracing::info!("mods: unloaded {id}");
    Ok(())
}

/// Enables or disables a mod for the next start (renames `name.dll` <-> `name.dll.off`).
pub fn set_enabled(id: &str, on: bool) -> Result<(), String> {
    let entry = find(id).ok_or_else(|| format!("mods: {id} is not in the mods folder"))?;
    if entry.proxy {
        return Err("mods: the xinput1_4.dll proxy is always enabled".to_owned());
    }
    if entry.enabled == on {
        return Ok(());
    }
    let dir = mods_dir().ok_or_else(|| "mods: the program does not know where it is".to_owned())?;
    let to = dir.join(if on { entry.id.clone() } else { format!("{}.off", entry.id) });
    if to.exists() {
        return Err(format!("mods: {} already exists", to.display()));
    }
    std::fs::rename(&entry.path, &to).map_err(|e| format!("mods: {}: {e}", entry.path.display()))?;
    tracing::info!("mods: {} {id}", if on { "enabled" } else { "disabled" });
    Ok(())
}

/// Removes a mod from the game: unloads it if it is loaded, then moves its file to
/// `mods\removed-<date>\`. Returns where it went.
pub fn remove(id: &str) -> Result<PathBuf, String> {
    let entry = find(id).ok_or_else(|| format!("mods: {id} is not in the mods folder"))?;
    if entry.proxy {
        return Err("mods: the xinput1_4.dll proxy cannot be removed here".to_owned());
    }
    if entry.loaded {
        unload(id)?;
    }
    let dir = entry.path.parent().map(Path::to_owned).ok_or_else(|| "mods: the program does not know where it is".to_owned())?;
    let removed = dir.join(format!("removed-{}", today()));
    std::fs::create_dir_all(&removed).map_err(|e| format!("{}: {e}", removed.display()))?;
    let dest = unique_path(&removed, &entry.file_name);
    std::fs::rename(&entry.path, &dest).map_err(|e| format!("mods: {}: {e}", entry.path.display()))?;
    if entry.plugin {
        move_companions(&removed, &entry.path, &dest);
    }
    tracing::info!("mods: removed {} -> {}", relative_name(&entry), dest.display());
    Ok(dest)
}

/// Where `install` put the chosen file and what kind of mod it is.
pub struct Install {
    pub name: String,
    /// A VISE plugin: it went into `plugins\` and loads on the next start.
    pub plugin: bool,
}

/// Copies a chosen `.dll` or `.asi` beside the game under a free name: plain DLL/ASI mods go into
/// `mods\`, VISE plugins (those exporting `vise_plugin_init`) go into `plugins\` together with their
/// same-named files such as the `.ini`.
pub fn install(source: &Path) -> Result<Install, String> {
    let file_name = source
        .file_name()
        .and_then(|name| name.to_str())
        .map(str::to_owned)
        .ok_or_else(|| "the chosen file has no name".to_owned())?;
    let lower = file_name.to_ascii_lowercase();
    if !(lower.ends_with(".dll") || lower.ends_with(".asi")) {
        return Err("choose a .dll or .asi file".to_owned());
    }
    if !source.is_file() {
        return Err(format!("{} is not a file", source.display()));
    }
    let plugin = is_vise_plugin(source);
    let dir = if plugin {
        plugins_dir().ok_or_else(|| "the program does not know where it is".to_owned())?
    } else {
        mods_dir().ok_or_else(|| "the program does not know where it is".to_owned())?
    };
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    if let (Ok(from), Ok(into)) = (source.canonicalize(), dir.canonicalize())
        && from.parent() == Some(into.as_path())
    {
        return Err("that file is already in the folder".to_owned());
    }
    let target = unique_path(&dir, &file_name);
    std::fs::copy(source, &target).map_err(|e| format!("{}: {e}", source.display()))?;
    if plugin {
        copy_companions(source, &target);
    }
    let installed = target.file_name().and_then(|name| name.to_str()).unwrap_or(&file_name).to_owned();
    tracing::info!("mods: added {installed} from {} ({})", source.display(), if plugin { "VISE plugin" } else { "mod" });
    Ok(Install { name: installed, plugin })
}

/// Copies the files beside `source` that share its stem (for example `VIronMan.ini`) beside `target`,
/// renamed to the stem `target` got.
fn copy_companions(source: &Path, target: &Path) {
    let (Some(src_dir), Some(stem), Some(tgt_stem), Some(tgt_dir)) = (
        source.parent(),
        source.file_stem().and_then(|s| s.to_str()),
        target.file_stem().and_then(|s| s.to_str()),
        target.parent(),
    ) else {
        return;
    };
    let source_name = source.file_name().and_then(|n| n.to_str()).unwrap_or("");
    let Ok(files) = std::fs::read_dir(src_dir) else { return };
    for file in files.flatten() {
        let path = file.path();
        if !path.is_file() || path.file_name().and_then(|n| n.to_str()) == Some(source_name) {
            continue;
        }
        if path.file_stem().and_then(|s| s.to_str()) != Some(stem) {
            continue;
        }
        let Some(ext) = path.extension().and_then(|e| e.to_str()) else { continue };
        let dest = tgt_dir.join(format!("{tgt_stem}.{ext}"));
        match std::fs::copy(&path, &dest) {
            Ok(_) => tracing::info!("mods: added {} from {}", dest.display(), path.display()),
            Err(e) => tracing::warn!("mods: could not copy {}: {e}", path.display()),
        }
    }
}

/// Moves the files beside `source` that share its stem (for example `VIronMan.ini`) into `removed`,
/// renamed to the stem `target` got. Used when a VISE plugin is removed.
fn move_companions(removed: &Path, source: &Path, target: &Path) {
    let (Some(src_dir), Some(stem), Some(tgt_stem)) = (
        source.parent(),
        source.file_stem().and_then(|s| s.to_str()),
        target.file_stem().and_then(|s| s.to_str()),
    ) else {
        return;
    };
    let source_name = source.file_name().and_then(|n| n.to_str()).unwrap_or("");
    let Ok(files) = std::fs::read_dir(src_dir) else { return };
    for file in files.flatten() {
        let path = file.path();
        if !path.is_file() || path.file_name().and_then(|n| n.to_str()) == Some(source_name) {
            continue;
        }
        if path.file_stem().and_then(|s| s.to_str()) != Some(stem) {
            continue;
        }
        let Some(ext) = path.extension().and_then(|e| e.to_str()) else { continue };
        let dest = unique_path(removed, &format!("{tgt_stem}.{ext}"));
        match std::fs::rename(&path, &dest) {
            Ok(()) => tracing::info!("mods: removed {} -> {}", path.display(), dest.display()),
            Err(e) => tracing::warn!("mods: could not move {}: {e}", path.display()),
        }
    }
}

/// Whether a `.dll`/`.asi` exports `vise_plugin_init` (it is a VISE plugin, loaded by VISE from `plugins\`).
pub fn is_vise_plugin(path: &Path) -> bool {
    pe_exports(path).iter().any(|name| name == "vise_plugin_init")
}

/// The export names of a PE file, read from its headers and export table only.
fn pe_exports(path: &Path) -> Vec<String> {
    use std::io::{Read, Seek, SeekFrom};
    fn u16_at(b: &[u8], at: usize) -> Option<u16> {
        Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?))
    }
    fn u32_at(b: &[u8], at: usize) -> Option<u32> {
        Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
    }
    fn read_at(file: &mut std::fs::File, at: u64, len: usize) -> Option<Vec<u8>> {
        file.seek(SeekFrom::Start(at)).ok()?;
        let mut buf = vec![0u8; len];
        file.read_exact(&mut buf).ok()?;
        Some(buf)
    }
    let mut out = Vec::new();
    let Ok(mut file) = std::fs::File::open(path) else { return out };
    let Some(dos) = read_at(&mut file, 0, 0x40) else { return out };
    if &dos[0..2] != b"MZ" {
        return out;
    }
    let Some(pe_at) = u32_at(&dos, 0x3C).map(u64::from) else { return out };
    let Some(pe) = read_at(&mut file, pe_at, 24) else { return out };
    if &pe[0..4] != b"PE\0\0" {
        return out;
    }
    let sections = u16_at(&pe, 6).unwrap_or(0) as usize;
    let opt_size = u16_at(&pe, 20).unwrap_or(0) as usize;
    let Some(opt) = read_at(&mut file, pe_at + 24, opt_size) else { return out };
    let Some(magic) = u16_at(&opt, 0) else { return out };
    let data_dirs = match magic {
        0x10B => 96,
        0x20B => 112,
        _ => return out,
    };
    let Some(export_rva) = u32_at(&opt, data_dirs) else { return out };
    if export_rva == 0 {
        return out;
    }
    let sec_at = pe_at + 24 + opt_size as u64;
    let Some(secs) = read_at(&mut file, sec_at, sections * 40) else { return out };
    let rva_to_offset = |rva: u32| -> Option<u64> {
        for i in 0..sections {
            let s = &secs[i * 40..i * 40 + 40];
            let virtual_size = u32_at(s, 8)?;
            let virtual_address = u32_at(s, 12)?;
            let raw_size = u32_at(s, 16)?;
            let raw_at = u32_at(s, 20)?;
            let span = virtual_size.max(raw_size);
            if rva >= virtual_address && rva - virtual_address < span {
                return Some(u64::from(raw_at) + u64::from(rva - virtual_address));
            }
        }
        None
    };
    let Some(exp_off) = rva_to_offset(export_rva) else { return out };
    let Some(exp) = read_at(&mut file, exp_off, 40) else { return out };
    let names = u32_at(&exp, 24).unwrap_or(0) as usize;
    let names_rva = u32_at(&exp, 32).unwrap_or(0);
    let Some(names_off) = rva_to_offset(names_rva) else { return out };
    let Some(table) = read_at(&mut file, names_off, names * 4) else { return out };
    for i in 0..names {
        let Some(name_rva) = u32_at(&table, i * 4) else { continue };
        let Some(name_off) = rva_to_offset(name_rva) else { continue };
        let Some(buf) = read_at(&mut file, name_off, 128) else { continue };
        let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        if let Ok(name) = std::str::from_utf8(&buf[..end]) {
            out.push(name.to_owned());
        }
    }
    out
}

fn unique_path(dir: &Path, file_name: &str) -> PathBuf {
    let first = dir.join(file_name);
    if !first.exists() {
        return first;
    }
    let path = Path::new(file_name);
    let stem = path.file_stem().and_then(|stem| stem.to_str()).unwrap_or(file_name);
    let ext = path.extension().and_then(|ext| ext.to_str()).map(|ext| format!(".{ext}")).unwrap_or_default();
    (2..)
        .map(|n| dir.join(format!("{stem} ({n}){ext}")))
        .find(|candidate| !candidate.exists())
        .unwrap_or(first)
}

#[cfg(windows)]
fn today() -> String {
    use windows_sys::Win32::Foundation::SYSTEMTIME;
    use windows_sys::Win32::System::SystemInformation::GetLocalTime;
    let mut time = SYSTEMTIME { wYear: 0, wMonth: 0, wDayOfWeek: 0, wDay: 0, wHour: 0, wMinute: 0, wSecond: 0, wMilliseconds: 0 };
    // SAFETY: plain local-time query into a local.
    unsafe { GetLocalTime(&mut time) };
    format!("{:04}{:02}{:02}", time.wYear, time.wMonth, time.wDay)
}

#[cfg(not(windows))]
fn today() -> String {
    "now".to_owned()
}

#[cfg(windows)]
fn load_path(id: &str, path: &Path, root: &Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::System::LibraryLoader::{
        LoadLibraryExW, LOAD_LIBRARY_SEARCH_APPLICATION_DIR, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR, LOAD_LIBRARY_SEARCH_SYSTEM32,
    };
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    let path = path.canonicalize().map_err(|e| e.to_string())?;
    if !path.starts_with(&root) {
        return Err(format!("{} is outside the program folder", path.display()));
    }
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    // SAFETY: a DLL from the program's own folder; the handle stays loaded until FreeLibrary.
    let module = unsafe {
        LoadLibraryExW(
            wide.as_ptr(),
            std::ptr::null_mut(),
            LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_APPLICATION_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32,
        )
    };
    if module.is_null() {
        return Err(std::io::Error::last_os_error().to_string());
    }
    LOADED.lock().unwrap_or_else(|e| e.into_inner()).push((id.to_owned(), module as usize));
    Ok(())
}

#[cfg(not(windows))]
fn load_path(_id: &str, _path: &Path, _root: &Path) -> Result<(), String> {
    Err("mods are only supported on Windows".to_owned())
}
