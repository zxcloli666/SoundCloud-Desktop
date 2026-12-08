use std::fs;
use std::path::Path;

use crate::install::relaunch::{bundle_executable, plan, plist_executable, restart_args};
use crate::install::windows::{
    Package, escape_msi, escape_nsis, msi_params, msiexec, nsis_params, package_of, prepare, sweep,
};
use crate::install::{self, Launch, Prepare, Step};
use crate::kind::InstallKind;

const MSI_HEAD: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];

const ESCAPE_CASES: [&str; 11] = [
    "something",
    "--flag",
    "--empty=",
    "--arg=value",
    "some space",
    "--arg value",
    "--arg=unwrapped space",
    "--arg=\"wrapped\"",
    "--arg=\"wrapped space\"",
    "--arg=midword\"wrapped space\"",
    "",
];

#[test]
fn escapes_msi_launch_args_like_the_old_updater() {
    let escaped = [
        "something",
        "--flag",
        "--empty=",
        "--arg=value",
        "\"\"some space\"\"",
        "\"\"--arg value\"\"",
        "--arg=\"\"unwrapped space\"\"",
        r#"--arg=""""""wrapped"""""""#,
        r#"--arg=""""""wrapped space"""""""#,
        r#"--arg=""midword""""wrapped space"""""""#,
        "\"\"\"\"",
    ];
    for (arg, expected) in ESCAPE_CASES.iter().zip(escaped) {
        assert_eq!(escape_msi(arg), expected, "{arg}");
    }
}

#[test]
fn escapes_nsis_launch_args_like_the_old_updater() {
    let escaped = [
        "something",
        "--flag",
        "--empty=",
        "--arg=value",
        "\"some space\"",
        "\"--arg value\"",
        "\"--arg=unwrapped space\"",
        "--arg=\\\"wrapped\\\"",
        "\"--arg=\\\"wrapped space\\\"\"",
        "\"--arg=midword\\\"wrapped space\\\"\"",
        "\"\"",
    ];
    for (arg, expected) in ESCAPE_CASES.iter().zip(escaped) {
        assert_eq!(escape_nsis(arg), expected, "{arg}");
    }
    assert_eq!(escape_nsis("--path=a/b"), "\"--path=a/b\"");
}

#[test]
fn windows_installer_commands() {
    let args = ["--minimized".to_owned(), "--x=a b".to_owned()];
    assert_eq!(
        nsis_params(&args),
        "/P /UPDATE /R /ARGS --minimized \"--x=a b\""
    );
    assert_eq!(nsis_params(&[]), "/P /UPDATE /R /ARGS");
    assert_eq!(
        msi_params(Path::new("C:\\Temp\\app.msi"), &args),
        "/i \"C:\\Temp\\app.msi\" /passive /promptrestart AUTOLAUNCHAPP=True LAUNCHAPPARGS=\"--minimized --x=\"\"a b\"\"\""
    );
    assert_eq!(
        msiexec(Some("C:\\Windows".to_owned())),
        Path::new("C:\\Windows\\System32\\msiexec.exe")
    );
    assert_eq!(msiexec(None), Path::new("msiexec.exe"));
}

#[test]
fn windows_package_is_read_from_the_file_head() {
    assert_eq!(package_of(b"MZ\x90\x00"), Some(Package::Nsis));
    assert_eq!(package_of(&MSI_HEAD), Some(Package::Msi));
    assert_eq!(package_of(b"PK\x03\x04"), None);
    assert_eq!(package_of(b""), None);
}

#[test]
fn windows_installer_is_copied_out_before_it_runs() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("update.part");
    fs::write(&file, b"MZ installer").unwrap();
    let args = ["--minimized".to_owned()];
    let step = prepare(
        &file,
        b"MZ installer",
        "9.2.0",
        &args,
        dir.path().to_path_buf(),
    )
    .unwrap();
    let Step::Shell { program, params } = step else {
        panic!("not a shell step")
    };
    assert_eq!(
        program.file_name().unwrap(),
        "soundcloud-desktop-9.2.0-installer.exe"
    );
    assert!(program.parent().unwrap().starts_with(dir.path()));
    assert_eq!(fs::read(&program).unwrap(), b"MZ installer");
    assert_eq!(params, "/P /UPDATE /R /ARGS --minimized");

    fs::write(&file, MSI_HEAD).unwrap();
    let step = prepare(&file, &MSI_HEAD, "9.2.0", &args, dir.path().to_path_buf()).unwrap();
    let Step::Shell { program, params } = step else {
        panic!("not a shell step")
    };
    assert_eq!(program.file_name().unwrap(), "msiexec.exe");
    assert!(params.starts_with("/i \""));
    assert!(params.contains("soundcloud-desktop-9.2.0-installer.msi\" /passive"));

    let refused = prepare(&file, b"PK", "9.2.0", &args, dir.path().to_path_buf()).unwrap_err();
    assert_eq!(refused.kind(), std::io::ErrorKind::InvalidData);
}

#[test]
fn prepare_matches_the_install_kind() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("update.part");
    let target = dir.path().join("SoundCloud.app");
    let job = |kind| Prepare {
        kind,
        file: &file,
        version: "9.2.0",
        target: &target,
        args: &[],
    };
    fs::write(&file, b"not an elf").unwrap();
    assert_eq!(
        install::prepare(&job(InstallKind::MacApp)).unwrap(),
        Step::MacApp {
            archive: file.clone(),
            bundle: target.clone()
        }
    );
    let refused = install::prepare(&job(InstallKind::AppImage)).unwrap_err();
    assert_eq!(refused.kind(), std::io::ErrorKind::InvalidData);
    let mut elf = b"\x7FELF".to_vec();
    elf.resize(64, 0);
    fs::write(&file, &elf).unwrap();
    assert_eq!(
        install::prepare(&job(InstallKind::AppImage)).unwrap(),
        Step::AppImage {
            file: file.clone(),
            target: target.clone()
        }
    );
    for kind in [
        InstallKind::Portable,
        InstallKind::Deb,
        InstallKind::Flatpak,
        InstallKind::Source,
    ] {
        assert_eq!(
            install::prepare(&job(kind)).unwrap_err().kind(),
            std::io::ErrorKind::Unsupported
        );
    }
}

#[test]
fn restart_keeps_only_plain_flags() {
    let args: Vec<String> = [
        "/path/app",
        "--autostart",
        "--minimized",
        "soundcloud://track/1",
        "-v",
        "--debug=1",
    ]
    .map(str::to_owned)
    .to_vec();
    assert_eq!(restart_args(&args), ["--minimized", "--debug=1"]);
    assert!(restart_args(&[]).is_empty());
}

#[test]
fn relaunch_targets_the_new_bundle_or_appimage() {
    let dir = tempfile::tempdir().unwrap();
    let bundle = dir.path().join("SoundCloud.app");
    let exe = bundle.join("Contents/MacOS/old-name");
    let args = ["--minimized".to_owned()];
    fs::create_dir_all(bundle.join("Contents")).unwrap();
    fs::write(
        bundle.join("Contents/Info.plist"),
        "<dict>\n  <key>CFBundleExecutable</key>\n  <string>soundcloud-desktop</string>\n</dict>",
    )
    .unwrap();
    assert_eq!(
        plan(InstallKind::MacApp, &bundle, &exe, &args),
        Some(Launch {
            program: bundle.join("Contents/MacOS/soundcloud-desktop"),
            args: args.to_vec(),
            env: Vec::new(),
        })
    );
    let appimage = dir.path().join("SoundCloud.AppImage");
    assert_eq!(
        plan(InstallKind::AppImage, &appimage, &appimage, &[])
            .unwrap()
            .program,
        appimage
    );
    assert_eq!(plan(InstallKind::Nsis, &exe, &exe, &args), None);
    assert_eq!(plan(InstallKind::Msi, &exe, &exe, &args), None);
    fs::remove_file(bundle.join("Contents/Info.plist")).unwrap();
    assert_eq!(
        bundle_executable(&bundle, &exe),
        bundle.join("Contents/MacOS/old-name")
    );
}

#[test]
fn reads_the_bundle_executable_name() {
    assert_eq!(
        plist_executable("<key>CFBundleExecutable</key><string>app</string>").as_deref(),
        Some("app")
    );
    assert_eq!(
        plist_executable("<key>CFBundleExecutable</key>\n\t<string> app </string>").as_deref(),
        Some("app")
    );
    assert_eq!(
        plist_executable("<key>CFBundleExecutable</key><string>../x</string>"),
        None
    );
    assert_eq!(
        plist_executable("<key>CFBundleExecutable</key><string></string>"),
        None
    );
    assert_eq!(
        plist_executable("<key>CFBundleName</key><string>app</string>"),
        None
    );
}

#[test]
fn msi_args_with_tabs_spaced_names_and_trailing_backslashes_stay_one_arg() {
    let cases = [
        ("--a\tb", "\"\"--a\tb\"\""),
        ("--a b=c", "\"\"--a b=c\"\""),
        (r"--dir=C:\my app\", r#"--dir=""C:\my app\\"""#),
        (r"C:\my dir\", r#"""C:\my dir\\"""#),
    ];
    for (arg, expected) in cases {
        assert_eq!(escape_msi(arg), expected, "{arg}");
    }
}

#[test]
fn old_installer_folders_are_swept() {
    let temp = tempfile::tempdir().unwrap();
    let stale = temp.path().join("soundcloud-desktop-9.2.0-updater-abc");
    let other = temp.path().join("someone-else-updater-abc");
    fs::create_dir_all(&stale).unwrap();
    fs::write(stale.join("soundcloud-desktop-9.2.0-installer.exe"), b"MZ").unwrap();
    fs::create_dir_all(&other).unwrap();
    sweep(temp.path());
    assert!(!stale.exists());
    assert!(other.exists());
}
