use std::ffi::OsString;
use std::path::PathBuf;

use sc_i18n::Lang;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UiMode {
    #[default]
    Interactive,
    Passive,
    Silent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AppMode {
    #[default]
    Install,
    Uninstall,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CliOptions {
    pub app_mode: AppMode,
    pub ui_mode: UiMode,
    pub update: bool,
    pub relaunch: bool,
    pub relaunch_args: Vec<String>,
    pub no_shortcuts: bool,
    pub install_dir: Option<PathBuf>,
    pub delete_data: bool,
    pub in_place: bool,
    pub force_webview2_missing: bool,
    pub webview2_download_only: bool,
    pub payload_dir: Option<PathBuf>,
    pub payload_archive: Option<PathBuf>,
    pub lang: Option<Lang>,
    pub log_file: Option<PathBuf>,
}

impl CliOptions {
    pub fn from_env(default_mode: AppMode) -> Self {
        let exe_is_uninstaller = std::env::current_exe()
            .ok()
            .and_then(|p| {
                p.file_name()
                    .map(|n| n.to_string_lossy().to_ascii_lowercase())
            })
            .is_some_and(|name| {
                name == "uninstall.exe" || name.starts_with("soundcloud-uninstall")
            });
        let base_mode = if exe_is_uninstaller {
            AppMode::Uninstall
        } else {
            default_mode
        };
        let args: Vec<OsString> = std::env::args_os().skip(1).collect();
        Self::parse_args(&args, base_mode)
    }

    pub fn parse_args<S: AsRef<std::ffi::OsStr>>(raw_args: &[S], default_mode: AppMode) -> Self {
        let args: Vec<String> = raw_args
            .iter()
            .map(|a| a.as_ref().to_string_lossy().into_owned())
            .collect();
        let mut opts = Self {
            app_mode: default_mode,
            ..Self::default()
        };
        let mut i = 0;
        let mut reading_app_args = false;

        while i < args.len() {
            let arg = &args[i];
            let upper = arg.to_ascii_uppercase();

            if reading_app_args {
                if is_installer_flag(&upper) {
                    reading_app_args = false;
                } else {
                    opts.relaunch_args.push(arg.clone());
                    i += 1;
                    continue;
                }
            }

            if upper == "/S" || upper == "--SILENT" || upper == "/SILENT" {
                opts.ui_mode = UiMode::Silent;
            } else if upper == "/P" || upper == "--PASSIVE" || upper == "/PASSIVE" {
                if opts.ui_mode != UiMode::Silent {
                    opts.ui_mode = UiMode::Passive;
                }
            } else if upper == "/UPDATE" || upper == "--UPDATE" {
                opts.update = true;
            } else if upper == "/R" || upper == "--RELAUNCH" {
                opts.relaunch = true;
            } else if upper == "/NS" || upper == "--NO-SHORTCUTS" {
                opts.no_shortcuts = true;
            } else if upper == "/UNINSTALL" || upper == "--UNINSTALL" {
                opts.app_mode = AppMode::Uninstall;
            } else if upper == "/DELETE-DATA" || upper == "--DELETE-DATA" || upper == "/PURGE" {
                opts.delete_data = true;
            } else if upper == "--IN-PLACE" {
                opts.in_place = true;
            } else if upper == "--FORCE-WEBVIEW2-MISSING" {
                opts.force_webview2_missing = true;
            } else if upper == "--WEBVIEW2-DOWNLOAD-ONLY" {
                opts.webview2_download_only = true;
            } else if upper == "/ARGS" || upper == "--ARGS" {
                reading_app_args = true;
            } else if let Some(rest) = strip_prefix_ci(arg, "/D=") {
                let mut joined = rest.to_owned();
                while let Some(next) = args.get(i + 1) {
                    if is_installer_flag(&next.to_ascii_uppercase()) {
                        break;
                    }
                    joined.push(' ');
                    joined.push_str(next);
                    i += 1;
                }
                let trimmed = trim_outer_quotes(joined.trim());
                if !trimmed.is_empty() {
                    opts.install_dir = Some(PathBuf::from(trimmed));
                }
            } else if let Some(rest) = strip_prefix_ci(arg, "_?=") {
                let mut joined = rest.to_owned();
                while let Some(next) = args.get(i + 1) {
                    if is_installer_flag(&next.to_ascii_uppercase()) {
                        break;
                    }
                    joined.push(' ');
                    joined.push_str(next);
                    i += 1;
                }
                let trimmed = trim_outer_quotes(joined.trim());
                opts.in_place = true;
                if !trimmed.is_empty() {
                    opts.install_dir = Some(PathBuf::from(trimmed));
                }
            } else if upper == "--DIR" || upper == "--TARGET-DIR" {
                if let Some(val) = args.get(i + 1) {
                    opts.install_dir = Some(PathBuf::from(val));
                    i += 1;
                }
            } else if upper == "--PAYLOAD-DIR" {
                if let Some(val) = args.get(i + 1) {
                    opts.payload_dir = Some(PathBuf::from(val));
                    i += 1;
                }
            } else if upper == "--PAYLOAD-ARCHIVE" {
                if let Some(val) = args.get(i + 1) {
                    opts.payload_archive = Some(PathBuf::from(val));
                    i += 1;
                }
            } else if upper == "--LANG" {
                if let Some(val) = args.get(i + 1) {
                    opts.lang = Some(Lang::parse(val));
                    i += 1;
                }
            } else if upper == "--LOG"
                && let Some(val) = args.get(i + 1)
            {
                opts.log_file = Some(PathBuf::from(val));
                i += 1;
            }
            i += 1;
        }
        opts
    }

    pub fn should_relaunch_after_install(&self) -> bool {
        self.relaunch && matches!(self.ui_mode, UiMode::Silent | UiMode::Passive)
    }
}

fn is_installer_flag(upper: &str) -> bool {
    matches!(
        upper,
        "/S" | "/P"
            | "/UPDATE"
            | "/R"
            | "/NS"
            | "/UNINSTALL"
            | "/DELETE-DATA"
            | "/PURGE"
            | "--SILENT"
            | "--PASSIVE"
            | "--UPDATE"
            | "--RELAUNCH"
            | "--NO-SHORTCUTS"
            | "--UNINSTALL"
            | "--DELETE-DATA"
            | "--IN-PLACE"
            | "--FORCE-WEBVIEW2-MISSING"
            | "--WEBVIEW2-DOWNLOAD-ONLY"
            | "--DIR"
            | "--TARGET-DIR"
            | "--PAYLOAD-DIR"
            | "--PAYLOAD-ARCHIVE"
            | "--LANG"
            | "--LOG"
    ) || upper.starts_with("/D=")
        || upper.starts_with("_?=")
}

fn strip_prefix_ci<'a>(input: &'a str, prefix: &str) -> Option<&'a str> {
    if input.len() < prefix.len() || !input.is_char_boundary(prefix.len()) {
        return None;
    }
    if input[..prefix.len()].eq_ignore_ascii_case(prefix) {
        Some(&input[prefix.len()..])
    } else {
        None
    }
}

fn trim_outer_quotes(s: &str) -> &str {
    s.strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .unwrap_or(s)
}
