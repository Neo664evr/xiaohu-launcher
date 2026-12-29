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

/// Every installed mod: the proxy first, then the files in `mods\` by name.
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
            enabled: true,
            loaded: is_loaded(PROXY),
        });
    }
    let mut mods = Vec::new();
    if let Ok(files) = std::fs::read_dir(root.join("mods")) {
        for file in files.flatten() {
            let path = file.path();
            if !path.is_file() {
                continue;
            }
            let Some(file_name) = path.file_name().and_then(|name| name.to_str()).map(str::to_owned) else { continue };
            let lower = file_name.to_ascii_lowercase();
            let (id, enabled) = if lower.ends_with(".dll") || lower.ends_with(".asi") {
                (file_name.clone(), true)
            } else if lower.ends_with(".dll.off") || lower.ends_with(".asi.off") {
                (file_name[..file_name.len() - 4].to_owned(), false)
            } else {
                continue;
            };
            mods.push(Entry { loaded: is_loaded(&id), id, file_name, path, proxy: false, enabled });
        }
    }
    // Enabled before disabled for the same name, then case-insensitive by id.
    mods.sort_by(|a, b| {
        b.enabled
            .cmp(&a.enabled)
            .then_with(|| a.id.to_ascii_lowercase().cmp(&b.id.to_ascii_lowercase()))
            .then_with(|| a.id.cmp(&b.id))
    });
    for entry in mods {
        if out.iter().any(|known| known.id == entry.id) {
            continue;
        }
        out.push(entry);
    }
    out
}

/// The installed mod with this id, if it is still there.
pub fn find(id: &str) -> Option<Entry> {
    entries().into_iter().find(|entry| entry.id == id)
}

/// The name the loader logs: relative to the program's folder.
fn relative_name(entry: &Entry) -> String {
    if entry.proxy { PROXY.to_owned() } else { format!("mods/{}", entry.file_name) }
}

/// Loads the proxy and every enabled mod, when loading at startup is on.
pub fn load_at_start() -> Result<(), String> {
    if !startup_on() {
        return Ok(());
    }
    let root = exe_dir().ok_or_else(|| "mods: the program does not know where it is".to_owned())?;
    for entry in entries() {
        if !entry.enabled {
            continue;
        }
        load_entry(&entry, &root)?;
    }
    Ok(())
}

fn load_entry(entry: &Entry, root: &Path) -> Result<(), String> {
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
    let dir = mods_dir().ok_or_else(|| "mods: the program does not know where it is".to_owned())?;
    let removed = dir.join(format!("removed-{}", today()));
    std::fs::create_dir_all(&removed).map_err(|e| format!("{}: {e}", removed.display()))?;
    let dest = unique_path(&removed, &entry.file_name);
    std::fs::rename(&entry.path, &dest).map_err(|e| format!("mods: {}: {e}", entry.path.display()))?;
    tracing::info!("mods: removed {} -> {}", relative_name(&entry), dest.display());
    Ok(dest)
}

/// Copies a chosen `.dll` or `.asi` into `mods\` under a free name. Returns the name it got there.
pub fn install(source: &Path) -> Result<String, String> {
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
    let dir = mods_dir().ok_or_else(|| "the program does not know where it is".to_owned())?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    if let (Ok(from), Ok(into)) = (source.canonicalize(), dir.canonicalize())
        && from.parent() == Some(into.as_path())
    {
        return Err("that file is already in the mods folder".to_owned());
    }
    let target = unique_path(&dir, &file_name);
    std::fs::copy(source, &target).map_err(|e| format!("{}: {e}", source.display()))?;
    let installed = target.file_name().and_then(|name| name.to_str()).unwrap_or(&file_name).to_owned();
    tracing::info!("mods: added {installed} from {}", source.display());
    Ok(installed)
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
