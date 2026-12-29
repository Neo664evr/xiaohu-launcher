//! The F1 menu's Mods tab (`crate::mods`): installed mods, a mod's action list (hot load and
//! unload, enable and disable for the next start, remove) shown like the other F1 lists, and
//! the manager rows (add a mod, open the mods folder, the startup switch).

use std::path::PathBuf;
use std::sync::Mutex;

use super::State;
use super::menu::{BACK, CONFIRM, DOWN, UP};
use super::tools::ListView;
use crate::mods as backend;

fn t(key: &str) -> &str {
    crate::panels::f1::base::core::i18n::text(key)
}

fn f(key: &str, args: &[&dyn std::fmt::Display]) -> String {
    crate::panels::f1::base::core::i18n::format(key, args)
}

fn say(s: &mut State, note: impl Into<String>) {
    s.menu.note = Some(note.into());
}

/// The name a row or list shows for a mod.
pub(super) fn display_name(entry: &backend::Entry) -> String {
    if entry.proxy {
        t("look.mods.proxy").to_owned()
    } else if entry.plugin {
        f("look.mods.plugin_name", &[&entry.id])
    } else {
        entry.id.clone()
    }
}

/// What state the mod is in, in the menu's language.
pub(super) fn status(entry: &backend::Entry) -> String {
    if entry.loaded {
        t("look.mods.loaded")
    } else if entry.enabled && entry.plugin {
        t("look.mods.enabled_restart")
    } else if entry.enabled {
        t("look.mods.enabled")
    } else {
        t("look.mods.disabled")
    }
    .to_owned()
}

/// The installed mods in list order (the proxy first, then the mods folder by name).
pub(super) fn entries() -> Vec<backend::Entry> {
    backend::entries()
}

/// The row name of the mod at `index` in [`entries`].
pub(super) fn label(index: usize) -> String {
    entries().get(index).map(display_name).unwrap_or_else(|| "?".to_owned())
}

/// Whether mods load at startup.
pub(super) fn startup_on() -> bool {
    backend::startup_on()
}

/// The variable that fixes the startup switch, if any.
pub(super) fn startup_fixed() -> Option<&'static str> {
    backend::startup_fixed()
}

/// The startup switch's values as `values_of` counts them: off, on (none when fixed).
pub(super) fn startup_values() -> Option<(usize, usize)> {
    if startup_fixed().is_some() {
        return None;
    }
    Some((2, usize::from(backend::startup_on())))
}

/// Sets the startup switch (kept in `mods\`).
pub(super) fn set_startup(s: &mut State, on: bool) {
    if let Some(var) = startup_fixed() {
        say(s, f("look.start.fixed_by", &[&var]));
        return;
    }
    if backend::startup_on() == on {
        return;
    }
    match backend::set_startup(on) {
        Ok(()) => say(s, t(if on { "look.mods.startup_on_note" } else { "look.mods.startup_off_note" })),
        Err(e) => say(s, f("look.mods.startup_failed", &[&e])),
    }
}

pub(super) fn toggle_startup(s: &mut State) {
    set_startup(s, !backend::startup_on());
}

pub(super) fn open_folder(s: &mut State) {
    let Some(dir) = backend::mods_dir() else {
        say(s, t("look.mods.missing"));
        return;
    };
    if let Err(e) = std::fs::create_dir_all(&dir) {
        say(s, f("look.mods.open_failed", &[&e.to_string()]));
        return;
    }
    match std::process::Command::new("explorer.exe").arg(&dir).spawn() {
        Ok(_) => say(s, f("look.mods.opened", &[&dir.display().to_string()])),
        Err(e) => say(s, f("look.mods.open_failed", &[&e.to_string()])),
    }
}

pub(super) fn refresh(s: &mut State) {
    let count = entries().len();
    say(s, f("look.mods.refreshed", &[&count]));
}

// ---------------------------------------------------------------- a mod's action list

#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    Load,
    Unload,
    Enable,
    Disable,
    Remove,
    Back,
}

fn actions(entry: Option<&backend::Entry>) -> Vec<Action> {
    let Some(entry) = entry else { return vec![Action::Back] };
    let mut out = Vec::new();
    // VISE plugins load and stay loaded until the game restarts: only enable, disable or remove
    // are offered, and only while the plugin is not loaded (a loaded module's file is locked).
    if entry.plugin {
        if !entry.loaded {
            out.push(if entry.enabled { Action::Disable } else { Action::Enable });
            out.push(Action::Remove);
        }
        out.push(Action::Back);
        return out;
    }
    if entry.proxy {
        out.push(if entry.loaded { Action::Unload } else { Action::Load });
    } else {
        if entry.loaded {
            out.push(Action::Unload);
        } else if entry.enabled {
            out.push(Action::Load);
        }
        if entry.enabled {
            out.push(Action::Disable);
        } else {
            out.push(Action::Enable);
        }
        out.push(Action::Remove);
    }
    out.push(Action::Back);
    out
}

fn action_label(action: Action) -> &'static str {
    t(match action {
        Action::Load => "look.mods.action.load",
        Action::Unload => "look.mods.action.unload",
        Action::Enable => "look.mods.action.enable",
        Action::Disable => "look.mods.action.disable",
        Action::Remove => "look.mods.action.remove",
        Action::Back => "look.mods.action.back",
    })
}

/// The per-mod action list, shown in place of the tab's rows (as IMPORT SAVE's list is).
pub(super) struct Page {
    id: String,
    name: String,
    at: usize,
    armed: bool,
}

pub(super) fn open_page(s: &mut State, index: usize) {
    let entries = entries();
    let Some(entry) = entries.get(index) else {
        say(s, t("look.mods.missing"));
        return;
    };
    s.menu.note = None;
    super::tools::open_mods(Page { id: entry.id.clone(), name: display_name(entry), at: 0, armed: false });
}

pub(super) fn point(page: &mut Page, row: usize) -> Option<bool> {
    let n = actions(backend::find(&page.id).as_ref()).len();
    if row >= n {
        return None;
    }
    let other = std::mem::replace(&mut page.at, row) != row;
    if other {
        page.armed = false;
    }
    Some(other)
}

pub(super) fn view(page: &Page) -> ListView {
    let entry = backend::find(&page.id);
    let acts = actions(entry.as_ref());
    let rows = acts.iter().map(|&action| (action_label(action).to_owned(), String::new())).collect();
    let about = match &entry {
        Some(entry) if entry.proxy => t("look.mods.proxy.about").to_owned(),
        Some(entry) if entry.plugin => f("look.mods.plugin_about", &[&entry.id, &status(entry)]),
        Some(entry) => f("look.mods.file_about", &[&entry.id, &status(entry)]),
        None => t("look.mods.missing_about").to_owned(),
    };
    ListView {
        title: page.name.clone(),
        rows,
        picked: page.at.min(acts.len().saturating_sub(1)),
        about_title: page.name.clone(),
        about,
    }
}

/// A key pressed on the action list. False: the list closes.
pub(super) fn act(s: &mut State, page: &mut Page, act: u32) -> bool {
    if act & BACK != 0 {
        return false;
    }
    let entry = backend::find(&page.id);
    let acts = actions(entry.as_ref());
    let n = acts.len();
    if n == 0 {
        return false;
    }
    page.at = page.at.min(n - 1);
    if act & UP != 0 {
        page.at = (page.at + n - 1) % n;
        page.armed = false;
    } else if act & DOWN != 0 {
        page.at = (page.at + 1) % n;
        page.armed = false;
    } else if act & CONFIRM != 0 {
        let action = acts[page.at];
        let name = page.name.clone();
        let was_armed = page.armed;
        if action != Action::Remove || was_armed {
            page.armed = false;
        }
        match action {
            Action::Back => return false,
            Action::Load => match backend::load(&page.id) {
                Ok(()) => say(s, f("look.mods.loaded_note", &[&name])),
                Err(e) => say(s, f("look.mods.load_failed", &[&name, &e])),
            },
            Action::Unload => match backend::unload(&page.id) {
                Ok(()) => say(s, f("look.mods.unloaded_note", &[&name])),
                Err(e) => say(s, f("look.mods.unload_failed", &[&name, &e])),
            },
            Action::Enable => match backend::set_enabled(&page.id, true) {
                Ok(()) => say(s, f("look.mods.enabled_note", &[&name])),
                Err(e) => say(s, f("look.mods.change_failed", &[&name, &e])),
            },
            Action::Disable => {
                // A loaded DLL is locked on Windows: unload it first, then rename it to .off.
                let loaded = entry.as_ref().is_some_and(|entry| entry.loaded);
                if loaded && let Err(e) = backend::unload(&page.id) {
                    say(s, f("look.mods.disable_unload_failed", &[&name, &e]));
                } else {
                    match backend::set_enabled(&page.id, false) {
                        Ok(()) if loaded => say(s, f("look.mods.disabled_unloaded_note", &[&name])),
                        Ok(()) => say(s, f("look.mods.disabled_note", &[&name])),
                        Err(e) => say(s, f("look.mods.change_failed", &[&name, &e])),
                    }
                }
            }
            Action::Remove => {
                if !was_armed {
                    page.armed = true;
                    say(s, f("look.mods.remove_again", &[&name]));
                } else {
                    match backend::remove(&page.id) {
                        Ok(dest) => {
                            say(s, f("look.mods.removed", &[&name, &dest.display().to_string()]));
                            return false;
                        }
                        Err(e) => say(s, f("look.mods.remove_failed", &[&name, &e])),
                    }
                }
            }
        }
    }
    true
}

// ---------------------------------------------------------------- the file dialog (Add mod)

#[derive(Default)]
enum Picking {
    #[default]
    Idle,
    Running,
    Done(Result<Option<PathBuf>, String>),
}

static PICK: Mutex<Picking> = Mutex::new(Picking::Idle);

fn picking() -> std::sync::MutexGuard<'static, Picking> {
    PICK.lock().unwrap_or_else(|e| e.into_inner())
}

/// Whether the Add mod dialog is open (the menu takes no input meanwhile).
pub(super) fn dialog_open() -> bool {
    matches!(*picking(), Picking::Running)
}

/// The dialog's result, once, if it has ended.
pub(super) fn take_picked() -> Option<Result<Option<PathBuf>, String>> {
    let mut state = picking();
    if matches!(*state, Picking::Done(_)) {
        match std::mem::take(&mut *state) {
            Picking::Done(result) => Some(result),
            _ => None,
        }
    } else {
        None
    }
}

/// ADD MOD: opens the file dialog in the mods folder, on a thread of its own.
pub(super) fn start_add(s: &mut State) {
    let start = backend::mods_dir().filter(|dir| dir.is_dir()).or_else(backend::exe_dir);
    if start_picker(start) {
        say(s, t("look.mods.picking"));
    } else {
        say(s, t("look.mods.picking_busy"));
    }
}

fn start_picker(start: Option<PathBuf>) -> bool {
    {
        let mut state = picking();
        if !matches!(*state, Picking::Idle) {
            return false;
        }
        *state = Picking::Running;
    }
    let owner = game_window();
    let spawned = std::thread::Builder::new().name("xiaohu-native-mods-dialog".into()).spawn(move || {
        let result = std::panic::catch_unwind(|| pick_file(owner, start.as_deref()))
            .unwrap_or_else(|_| Err("the file dialog failed".to_owned()));
        *picking() = Picking::Done(result);
    });
    if spawned.is_err() {
        *picking() = Picking::Idle;
        return false;
    }
    true
}

/// What the file dialog gave: the installed mod's name, or why not.
pub(super) fn finish_pick(result: Result<Option<PathBuf>, String>) -> String {
    match result {
        Ok(None) => t("look.mods.cancelled").to_owned(),
        Ok(Some(path)) => match backend::install(&path) {
            Ok(done) if done.plugin => f("look.mods.added_plugin", &[&done.name]),
            Ok(done) => f("look.mods.added", &[&done.name]),
            Err(e) => f("look.mods.add.failed", &[&e]),
        },
        Err(e) => f("look.mods.add.failed", &[&e]),
    }
}

#[cfg(windows)]
fn game_window() -> isize {
    use windows_sys::Win32::System::Threading::GetCurrentProcessId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    // SAFETY: plain queries; the handle is only passed on.
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return 0;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == GetCurrentProcessId() { hwnd as isize } else { 0 }
    }
}

#[cfg(not(windows))]
fn game_window() -> isize {
    0
}

/// The native open-file dialog (IFileOpenDialog): a .dll or .asi, none if cancelled.
#[cfg(windows)]
fn pick_file(owner: isize, start: Option<&std::path::Path>) -> Result<Option<PathBuf>, String> {
    use std::ffi::OsString;
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize,
    };
    use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
    use windows::Win32::UI::Shell::{
        FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, FOS_NOCHANGEDIR, FOS_PATHMUSTEXIST, FileOpenDialog, IFileOpenDialog, IShellItem,
        SHCreateItemFromParsingName, SIGDN_FILESYSPATH,
    };
    use windows::core::{HRESULT, PCWSTR, w};

    const ERROR_CANCELLED: u32 = 1223;
    // SAFETY: COM on a thread of its own, initialised and uninitialised here;
    // every interface is released before CoUninitialize.
    unsafe {
        let init = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        if init.is_err() {
            return Err(format!("COM did not start ({init:?})"));
        }
        let result = (|| -> windows::core::Result<Option<PathBuf>> {
            let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
            let options = dialog.GetOptions()?;
            dialog.SetOptions(options | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST | FOS_FILEMUSTEXIST | FOS_NOCHANGEDIR)?;
            dialog.SetTitle(w!("Add mod (.dll or .asi)"))?;
            let types = [
                COMDLG_FILTERSPEC { pszName: w!("Mods (*.dll, *.asi)"), pszSpec: w!("*.dll;*.asi") },
                COMDLG_FILTERSPEC { pszName: w!("All files"), pszSpec: w!("*.*") },
            ];
            dialog.SetFileTypes(&types)?;
            if let Some(start) = start {
                let wide: Vec<u16> = start.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
                if let Ok(item) = SHCreateItemFromParsingName::<_, _, IShellItem>(PCWSTR(wide.as_ptr()), None) {
                    let _ = dialog.SetFolder(&item);
                }
            }
            let parent = (owner != 0).then(|| HWND(owner as *mut core::ffi::c_void));
            if let Err(e) = dialog.Show(parent) {
                if e.code() == HRESULT::from_win32(ERROR_CANCELLED) {
                    return Ok(None);
                }
                return Err(e);
            }
            let item = dialog.GetResult()?;
            let name = item.GetDisplayName(SIGDN_FILESYSPATH)?;
            let path = PathBuf::from(OsString::from_wide(name.as_wide()));
            CoTaskMemFree(Some(name.0 as *const core::ffi::c_void));
            Ok(Some(path))
        })();
        CoUninitialize();
        result.map_err(|e| e.to_string())
    }
}

#[cfg(not(windows))]
fn pick_file(_owner: isize, _start: Option<&std::path::Path>) -> Result<Option<PathBuf>, String> {
    Err("no file dialog on this host".to_owned())
}
