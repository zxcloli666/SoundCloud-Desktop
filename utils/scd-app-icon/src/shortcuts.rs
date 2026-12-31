use std::collections::HashSet;
use std::ffi::{OsString, c_void};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

use windows::Win32::System::Com::{
    COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree, CoUninitialize,
};
use windows::Win32::UI::Shell::{
    FOLDERID_CommonPrograms, FOLDERID_Desktop, FOLDERID_Programs, FOLDERID_PublicDesktop,
    FOLDERID_UserPinned, KF_FLAG_DEFAULT, SHCNE_ASSOCCHANGED, SHCNE_UPDATEDIR, SHCNF_FLUSH,
    SHCNF_IDLIST, SHCNF_PATHW, SHChangeNotify, SHGetKnownFolderPath,
};
use windows::core::{GUID, PCWSTR};

use crate::win_link::{normalize_path, repoint};

struct FolderSpec {
    path: PathBuf,
    best_effort: bool,
}

pub(crate) fn repoint_all(
    exe: &Path,
    icon: Option<&Path>,
    force_assoc: bool,
) -> Result<bool, String> {
    in_com(|| {
        let exe_norm = normalize_path(exe);
        let mut changed_dirs = HashSet::new();
        let mut any_changed = false;
        let mut failed = Vec::new();

        for spec in folders() {
            for link in links(&spec.path) {
                match repoint(&link, &exe_norm, exe, icon) {
                    Ok(true) => {
                        any_changed = true;
                        if let Some(parent) = link.parent() {
                            changed_dirs.insert(parent.to_path_buf());
                        }
                    }
                    Ok(false) => {}
                    Err(error) if spec.best_effort => {
                        tracing::debug!(
                            path = %link.display(),
                            %error,
                            "skipping non-writable shared shortcut"
                        );
                    }
                    Err(error) => failed.push(format!("{}: {error}", link.display())),
                }
            }
        }

        for dir in &changed_dirs {
            unsafe { notify_dir(dir) };
        }
        if failed.is_empty() {
            crate::win_reg::update_registry_icons(exe, icon);
        }
        if any_changed || force_assoc {
            unsafe {
                SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST | SHCNF_FLUSH, None, None);
            }
        }

        if failed.is_empty() {
            Ok(any_changed)
        } else {
            Err(failed.join("; "))
        }
    })
}

pub(crate) fn in_com<T>(work: impl FnOnce() -> T) -> T {
    let entered = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
    let done = work();
    if entered {
        unsafe { CoUninitialize() };
    }
    done
}

fn folders() -> Vec<FolderSpec> {
    let mut out = Vec::new();
    let mut push_dir = |path: PathBuf, best_effort: bool, recurse_depth: usize| {
        if !path.is_dir() {
            return;
        }
        out.push(FolderSpec {
            path: path.clone(),
            best_effort,
        });
        if recurse_depth > 0 {
            collect_subdirs(&path, best_effort, recurse_depth, &mut out);
        }
    };

    if let Some(dir) = known_folder(&FOLDERID_Desktop) {
        push_dir(dir, false, 0);
    }
    if let Some(dir) = known_folder(&FOLDERID_Programs) {
        push_dir(dir, false, 2);
    }
    if let Some(pinned) = known_folder(&FOLDERID_UserPinned) {
        push_dir(pinned.join("TaskBar"), false, 1);
        push_dir(pinned.join("StartMenu"), false, 1);
        push_dir(pinned.join("ImplicitAppShortcuts"), false, 2);
    }
    if let Some(dir) = known_folder(&FOLDERID_PublicDesktop) {
        push_dir(dir, true, 0);
    }
    if let Some(dir) = known_folder(&FOLDERID_CommonPrograms) {
        push_dir(dir, true, 2);
    }
    out
}

fn collect_subdirs(dir: &Path, best_effort: bool, depth: usize, out: &mut Vec<FolderSpec>) {
    if depth == 0 {
        return;
    }
    for sub in entries(dir).into_iter().filter(|p| p.is_dir()) {
        out.push(FolderSpec {
            path: sub.clone(),
            best_effort,
        });
        collect_subdirs(&sub, best_effort, depth - 1, out);
    }
}

fn known_folder(id: &GUID) -> Option<PathBuf> {
    unsafe {
        let path = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let text = OsString::from_wide(path.as_wide());
        CoTaskMemFree(Some(path.as_ptr() as *const c_void));
        Some(PathBuf::from(text))
    }
}

fn entries(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir)
        .map(|entries| entries.flatten().map(|entry| entry.path()).collect())
        .unwrap_or_default()
}

pub(crate) fn links(dir: &Path) -> Vec<PathBuf> {
    let mut found = entries(dir);
    found.retain(|path| {
        path.is_file()
            && path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("lnk"))
    });
    found
}

unsafe fn notify_dir(dir: &Path) {
    let path: Vec<u16> = dir.as_os_str().encode_wide().chain([0]).collect();
    let path = PCWSTR(path.as_ptr());
    unsafe {
        SHChangeNotify(
            SHCNE_UPDATEDIR,
            SHCNF_PATHW | SHCNF_FLUSH,
            Some(path.as_ptr().cast()),
            None,
        );
    }
}
