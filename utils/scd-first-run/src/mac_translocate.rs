use std::ffi::{CStr, CString, OsStr, c_char, c_int, c_void};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::mac_ops::MoveError;

type CFAllocatorRef = *const c_void;
type CFURLRef = *const c_void;
type CFErrorRef = *const c_void;

type FnCFURLCreate = unsafe extern "C" fn(CFAllocatorRef, *const u8, isize, u8) -> CFURLRef;
type FnCFURLGetPath = unsafe extern "C" fn(CFURLRef, u8, *mut u8, isize) -> u8;
type FnCFRelease = unsafe extern "C" fn(*const c_void);
type FnIsTranslocated = unsafe extern "C" fn(CFURLRef, *mut u8, *mut CFErrorRef) -> u8;
type FnCreateOriginal = unsafe extern "C" fn(CFURLRef, *mut CFErrorRef) -> CFURLRef;

const SWAP_BUNDLE_JXA: &str = r#"function run(argv) {
  ObjC.import("stdio");
  return $.renamex_np(argv[0], argv[1], 2) === 0 ? "swapped" : "failed";
}"#;

pub fn resolve_translocated_bundle(bundle: &Path) -> Option<PathBuf> {
    unsafe {
        let cf_path =
            CString::new("/System/Library/Frameworks/CoreFoundation.framework/CoreFoundation")
                .ok()?;
        let sec_path =
            CString::new("/System/Library/Frameworks/Security.framework/Security").ok()?;
        let cf = libc::dlopen(cf_path.as_ptr(), libc::RTLD_LAZY);
        let sec = libc::dlopen(sec_path.as_ptr(), libc::RTLD_LAZY);
        if cf.is_null() || sec.is_null() {
            if !cf.is_null() {
                libc::dlclose(cf);
            }
            if !sec.is_null() {
                libc::dlclose(sec);
            }
            return None;
        }
        let result = query_translocation(cf, sec, bundle);
        libc::dlclose(sec);
        libc::dlclose(cf);
        result
    }
}

unsafe fn query_translocation(cf: *mut c_void, sec: *mut c_void, bundle: &Path) -> Option<PathBuf> {
    let create_url: FnCFURLCreate =
        unsafe { std::mem::transmute(load_sym(cf, c"CFURLCreateFromFileSystemRepresentation")?) };
    let get_path: FnCFURLGetPath =
        unsafe { std::mem::transmute(load_sym(cf, c"CFURLGetFileSystemRepresentation")?) };
    let cf_release: FnCFRelease = unsafe { std::mem::transmute(load_sym(cf, c"CFRelease")?) };
    let is_trans: FnIsTranslocated =
        unsafe { std::mem::transmute(load_sym(sec, c"SecTranslocateIsTranslocatedURL")?) };
    let orig_url_fn: FnCreateOriginal =
        unsafe { std::mem::transmute(load_sym(sec, c"SecTranslocateCreateOriginalPathForURL")?) };

    let raw = bundle.as_os_str().as_bytes();
    let url = unsafe { create_url(std::ptr::null(), raw.as_ptr(), raw.len() as isize, 1) };
    if url.is_null() {
        return None;
    }

    let mut flag: u8 = 0;
    let mut err: CFErrorRef = std::ptr::null();
    let ok = unsafe { is_trans(url, &mut flag, &mut err) };
    if !err.is_null() {
        unsafe { cf_release(err) };
    }
    if ok == 0 || flag == 0 {
        unsafe { cf_release(url) };
        return None;
    }

    let mut err2: CFErrorRef = std::ptr::null();
    let orig = unsafe { orig_url_fn(url, &mut err2) };
    if !err2.is_null() {
        unsafe { cf_release(err2) };
    }
    unsafe { cf_release(url) };
    if orig.is_null() {
        return None;
    }

    let mut buf = vec![0u8; 4096];
    let got = unsafe { get_path(orig, 1, buf.as_mut_ptr(), buf.len() as isize) };
    unsafe { cf_release(orig) };
    if got == 0 {
        return None;
    }
    let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    buf.truncate(end);
    if buf.is_empty() {
        return None;
    }
    Some(PathBuf::from(std::ffi::OsString::from_vec(buf)))
}

unsafe fn load_sym(handle: *mut c_void, name: &CStr) -> Option<*mut c_void> {
    let ptr = unsafe { libc::dlsym(handle, name.as_ptr() as *const c_char) };
    (!ptr.is_null()).then_some(ptr)
}

pub fn run_privileged_move(source: &Path, dest: &Path) -> Result<(), MoveError> {
    let parent = dest
        .parent()
        .ok_or_else(|| MoveError::Failed("destination has no parent folder".to_owned()))?;
    let name = dest
        .file_name()
        .and_then(OsStr::to_str)
        .unwrap_or(crate::MAC_BUNDLE_NAME);
    let pid = std::process::id();
    let stage = parent.join(format!(".{name}.stage-{pid}"));
    let backup = parent.join(format!(".{name}.backup-{pid}"));
    let cmd = build_privileged_shell(source, dest, &stage, &backup);
    let script = format!(
        "do shell script {} with administrator privileges",
        applescript_quote(&cmd)
    );
    let output = Command::new("/usr/bin/osascript")
        .args(["-e", &script])
        .output()
        .map_err(|e| MoveError::Failed(format!("osascript launch failed: {e}")))?;
    if output.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
    let lower = stderr.to_ascii_lowercase();
    if stderr.contains("-128")
        || lower.contains("user canceled")
        || lower.contains("user cancelled")
    {
        return Err(MoveError::AdminCancelled);
    }
    let detail = if stderr.is_empty() {
        format!("exit code {:?}", output.status.code())
    } else {
        stderr
    };
    Err(MoveError::Failed(format!(
        "administrator copy failed: {detail}"
    )))
}

fn build_privileged_shell(source: &Path, dest: &Path, stage: &Path, backup: &Path) -> String {
    let src = sh_quote(source);
    let dst = sh_quote(dest);
    let stg = sh_quote(stage);
    let bkp = sh_quote(backup);
    let jxa = sh_quote(Path::new(SWAP_BUNDLE_JXA));
    format!(
        "set -e; rm -rf {stg} {bkp}; /usr/bin/ditto {src} {stg}; /usr/bin/xattr -dr com.apple.quarantine {stg} 2>/dev/null || true; if [ -e {dst} ]; then case \"$(/usr/bin/osascript -l JavaScript -e {jxa} {stg} {dst} 2>/dev/null)\" in swapped) rm -rf {stg};; *) mv -f {dst} {bkp} && {{ mv -f {stg} {dst} || {{ mv -f {bkp} {dst}; rm -rf {stg}; exit 1; }}; }} && rm -rf {bkp};; esac; else mv -f {stg} {dst}; fi; /usr/bin/touch {dst}"
    )
}

pub fn sh_quote(path: &Path) -> String {
    format!("'{}'", path.to_string_lossy().replace('\'', r"'\''"))
}

fn applescript_quote(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', r"\\").replace('"', "\\\""))
}

pub fn process_alive(pid: c_int) -> bool {
    unsafe { libc::kill(pid, 0) == 0 }
}
