use std::path::PathBuf;
use std::process::ExitCode;

use scd_package::linux_appimage::build_appimage;
use scd_package::linux_deb::build_deb;
use scd_package::linux_rpm::build_rpm;
use scd_package::macos::{MacAppOptions, build_app_and_archive};
use scd_package::macos_dmg::{MacDmgOptions, build_dmg, render_dmg_backgrounds};
use scd_package::manifest::{ManifestOptions, write_manifest};
use scd_package::metainfo::write_metainfo;
use scd_package::sign::{sign_from_env, verify_file};
use scd_package::webview2::fetch_webview2_bootstrapper;
use scd_package::windows_msi::build_windows_msi;
use scd_package::windows_setup::build_windows_setup;
use scd_package::{GITHUB_REPO, MIRROR_BASE};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let Some(cmd) = args.next() else {
        return Err(usage());
    };
    let rest: Vec<String> = args.collect();
    match cmd.as_str() {
        "mac-app" => cmd_mac_app(&rest),
        "dmg-bg" => cmd_dmg_bg(&rest),
        "mac-dmg" => cmd_mac_dmg(&rest),
        "linux-deb" => cmd_linux_deb(&rest),
        "linux-rpm" => cmd_linux_rpm(&rest),
        "linux-appimage" => cmd_linux_appimage(&rest),
        "windows-setup" => cmd_windows_setup(&rest),
        "windows-msi" => cmd_windows_msi(&rest),
        "webview2" => cmd_webview2(&rest),
        "metainfo" => cmd_metainfo(&rest),
        "sign" => cmd_sign(&rest),
        "verify" => cmd_verify(&rest),
        "manifest" => cmd_manifest(&rest),
        "-h" | "--help" => {
            println!("{}", usage());
            Ok(())
        }
        other => Err(format!("unknown subcommand: {other}\n{}", usage())),
    }
}

fn usage() -> String {
    "usage: scd-package <subcommand> [options]\n\
     subcommands:\n  \
       mac-app        --bin <path> --version <ver> --arch <arm64|x64> --out <dir> [--sign-identity <id>] [--notarize]\n  \
       dmg-bg         --version <ver> --out <dir>\n  \
       mac-dmg        --app <path> --version <ver> --arch <aarch64|x64> --out <dir> [--sign-identity <id>] [--notarize]\n  \
       linux-deb      --bin <path> --version <ver> --arch <amd64|arm64> --out <dir> [--tag <tag>]\n  \
       linux-rpm      --bin <path> --version <ver> --arch <x86_64|aarch64> --out <dir> [--tag <tag>]\n  \
       linux-appimage --bin <path> --version <ver> --arch <amd64|aarch64> --out <dir> [--tag <tag>]\n  \
       windows-setup  --app-exe <path> --uninstall-exe <path> --version <ver> --out <dir> [--target-dir <dir>]\n  \
       windows-msi    --app-exe <path> --version <ver> --out <dir> [--webview2-bootstrapper <path>]\n  \
       webview2       --out <path>\n  \
       metainfo       --version <ver> --out <path> [--tag <tag>] [--app-id <id>] [--desktop-id <id>]\n  \
       sign           --version <ver> <file>...\n  \
       verify         --pubkey <b64> --version <ver> --file <path> --sig <path>\n  \
       manifest       --dir <dir> --version <ver> [--tag <tag>] [--repo <owner/repo>] [--mirror <url>] [--pubkey <b64>]"
        .to_owned()
}

fn cmd_mac_app(args: &[String]) -> Result<(), String> {
    let binary = PathBuf::from(req_opt(args, "--bin")?);
    let version = req_opt(args, "--version")?;
    let arch = req_opt(args, "--arch")?;
    let out_dir = PathBuf::from(req_opt(args, "--out")?);
    let env_id = std::env::var("APPLE_SIGNING_IDENTITY").ok();
    let sign_identity = opt(args, "--sign-identity")
        .or(env_id.as_deref())
        .filter(|s| !s.trim().is_empty());
    let notarize = has_flag(args, "--notarize");
    let (app, tar_gz) = build_app_and_archive(&MacAppOptions {
        binary: &binary,
        version,
        arch,
        out_dir: &out_dir,
        sign_identity,
        notarize,
    })?;
    println!("app={}", app.display());
    println!("archive={}", tar_gz.display());
    Ok(())
}

fn cmd_dmg_bg(args: &[String]) -> Result<(), String> {
    let version = req_opt(args, "--version")?;
    let out_dir = PathBuf::from(req_opt(args, "--out")?);
    let (p1, p2) = render_dmg_backgrounds(version, &out_dir)?;
    println!("bg_1x={}", p1.display());
    println!("bg_2x={}", p2.display());
    Ok(())
}

fn cmd_mac_dmg(args: &[String]) -> Result<(), String> {
    let app = PathBuf::from(req_opt(args, "--app")?);
    let version = req_opt(args, "--version")?;
    let arch = req_opt(args, "--arch")?;
    let out_dir = PathBuf::from(req_opt(args, "--out")?);
    let env_id = std::env::var("APPLE_SIGNING_IDENTITY").ok();
    let sign_identity = opt(args, "--sign-identity")
        .or(env_id.as_deref())
        .filter(|s| !s.trim().is_empty());
    let notarize = has_flag(args, "--notarize");
    let dmg = build_dmg(&MacDmgOptions {
        app_bundle: &app,
        version,
        arch,
        out_dir: &out_dir,
        sign_identity,
        notarize,
    })?;
    println!("dmg={}", dmg.display());
    Ok(())
}

fn cmd_linux_deb(args: &[String]) -> Result<(), String> {
    let binary = PathBuf::from(req_opt(args, "--bin")?);
    let version = req_opt(args, "--version")?;
    let arch = req_opt(args, "--arch")?;
    let out_dir = PathBuf::from(req_opt(args, "--out")?);
    let tag = opt(args, "--tag");
    let deb = build_deb(&binary, version, arch, &out_dir, tag)?;
    println!("deb={}", deb.display());
    Ok(())
}

fn cmd_linux_rpm(args: &[String]) -> Result<(), String> {
    let binary = PathBuf::from(req_opt(args, "--bin")?);
    let version = req_opt(args, "--version")?;
    let arch = req_opt(args, "--arch")?;
    let out_dir = PathBuf::from(req_opt(args, "--out")?);
    let tag = opt(args, "--tag");
    let rpm_path = build_rpm(&binary, version, arch, &out_dir, tag)?;
    println!("rpm={}", rpm_path.display());
    Ok(())
}

fn cmd_linux_appimage(args: &[String]) -> Result<(), String> {
    let binary = PathBuf::from(req_opt(args, "--bin")?);
    let version = req_opt(args, "--version")?;
    let arch = req_opt(args, "--arch")?;
    let out_dir = PathBuf::from(req_opt(args, "--out")?);
    let tag = opt(args, "--tag");
    let appimage = build_appimage(&binary, version, arch, &out_dir, tag)?;
    println!("appimage={}", appimage.display());
    Ok(())
}

fn cmd_windows_setup(args: &[String]) -> Result<(), String> {
    let app_exe = PathBuf::from(req_opt(args, "--app-exe")?);
    let uninstall_exe = PathBuf::from(req_opt(args, "--uninstall-exe")?);
    let version = req_opt(args, "--version")?;
    let out_dir = PathBuf::from(req_opt(args, "--out")?);
    let target_dir = opt(args, "--target-dir").map(PathBuf::from);
    let setup = build_windows_setup(
        &app_exe,
        &uninstall_exe,
        version,
        &out_dir,
        target_dir.as_deref(),
    )?;
    println!("setup={}", setup.display());
    Ok(())
}

fn cmd_windows_msi(args: &[String]) -> Result<(), String> {
    let app_exe = PathBuf::from(req_opt(args, "--app-exe")?);
    let version = req_opt(args, "--version")?;
    let out_dir = PathBuf::from(req_opt(args, "--out")?);
    let wv2 = opt(args, "--webview2-bootstrapper").map(PathBuf::from);
    let msi = build_windows_msi(&app_exe, version, &out_dir, wv2.as_deref())?;
    println!("msi={}", msi.display());
    Ok(())
}

fn cmd_webview2(args: &[String]) -> Result<(), String> {
    let out = PathBuf::from(req_opt(args, "--out")?);
    let bytes = fetch_webview2_bootstrapper(&out)?;
    println!("webview2={} ({bytes} bytes)", out.display());
    Ok(())
}

fn cmd_metainfo(args: &[String]) -> Result<(), String> {
    let version = req_opt(args, "--version")?;
    let out = PathBuf::from(req_opt(args, "--out")?);
    let tag = opt(args, "--tag");
    let app_id = opt(args, "--app-id");
    let desktop_id = opt(args, "--desktop-id");
    write_metainfo(&out, version, tag, app_id, desktop_id)?;
    println!("metainfo={}", out.display());
    Ok(())
}

fn cmd_sign(args: &[String]) -> Result<(), String> {
    let version = req_opt(args, "--version")?;
    let files = positional_files(args, &["--version"]);
    if files.is_empty() {
        return Err("sign requires at least one file".to_owned());
    }
    let sigs = sign_from_env(&files, version)?;
    for sig in sigs {
        println!("sig={}", sig.display());
    }
    Ok(())
}

fn cmd_verify(args: &[String]) -> Result<(), String> {
    let pubkey = req_opt(args, "--pubkey")?;
    let version = req_opt(args, "--version")?;
    let file = PathBuf::from(req_opt(args, "--file")?);
    let sig_path = PathBuf::from(req_opt(args, "--sig")?);
    let sig_b64 = std::fs::read_to_string(&sig_path)
        .map_err(|e| format!("read {}: {e}", sig_path.display()))?;
    verify_file(&file, &sig_b64, pubkey, version)?;
    println!("verified={}", file.display());
    Ok(())
}

fn cmd_manifest(args: &[String]) -> Result<(), String> {
    let dir = PathBuf::from(req_opt(args, "--dir")?);
    let version = req_opt(args, "--version")?;
    let env_repo = std::env::var("GITHUB_REPOSITORY").ok();
    let env_mirror = std::env::var("UPDATER_MIRROR_BASE").ok();
    let env_pubkey = std::env::var("TAURI_UPDATER_PUBKEY").ok();
    let mut opts = ManifestOptions::new(&dir, version);
    opts.tag = opt(args, "--tag");
    opts.repo = opt(args, "--repo")
        .or(env_repo.as_deref())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(GITHUB_REPO);
    opts.mirror = opt(args, "--mirror")
        .or(env_mirror.as_deref())
        .unwrap_or(MIRROR_BASE);
    opts.pubkey = opt(args, "--pubkey")
        .or(env_pubkey.as_deref())
        .filter(|s| !s.trim().is_empty());
    match write_manifest(&opts)? {
        Some(path) => println!("manifest={}", path.display()),
        None => println!("manifest=skipped"),
    }
    Ok(())
}

fn opt<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    args.windows(2)
        .find(|w| w[0] == flag)
        .map(|w| w[1].as_str())
}

fn req_opt<'a>(args: &'a [String], flag: &str) -> Result<&'a str, String> {
    opt(args, flag).ok_or_else(|| format!("missing required option {flag}"))
}

fn has_flag(args: &[String], flag: &str) -> bool {
    args.iter().any(|a| a == flag)
}

fn positional_files(args: &[String], value_flags: &[&str]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let cur = args[i].as_str();
        if value_flags.contains(&cur) {
            i += 2;
            continue;
        }
        if cur.starts_with('-') {
            i += 1;
            continue;
        }
        out.push(PathBuf::from(cur));
        i += 1;
    }
    out
}
