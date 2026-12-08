use std::path::PathBuf;

use scd_first_run::appimage::{AppImagePlan, inspect_appimage_state, install_appimage_integration};

fn main() {
    let mut args = std::env::args().skip(1);
    let out_root = PathBuf::from(args.next().expect("usage: appimage_proof <out_dir>"));
    let home = out_root.join("home");
    let data = out_root.join("data");

    let xdg_normal = out_root.join("xdg-normal");
    let app_normal = home.join("Apps/SoundCloud.AppImage");
    let plan = inspect_appimage_state(Some(&app_normal), &xdg_normal, &data, Some(&home));
    assert!(matches!(plan, AppImagePlan::PromptUser { .. }));
    let normal_desktop = install_appimage_integration(&app_normal, &xdg_normal).expect("normal");
    assert_eq!(
        inspect_appimage_state(Some(&app_normal), &xdg_normal, &data, Some(&home)),
        AppImagePlan::Nothing
    );

    let xdg_spaced = out_root.join("xdg-spaced");
    let app_spaced = home.join("My Apps/SoundCloud 9.1.0.AppImage");
    let spaced_desktop = install_appimage_integration(&app_spaced, &xdg_spaced).expect("spaced");

    let moved_app = home.join("Moved Apps/SoundCloud 9.2.0.AppImage");
    assert_eq!(
        inspect_appimage_state(Some(&moved_app), &xdg_spaced, &data, Some(&home)),
        AppImagePlan::RefreshInPlace {
            appimage_path: moved_app.clone(),
            xdg_data_home: xdg_spaced.clone(),
        }
    );
    install_appimage_integration(&moved_app, &xdg_spaced).expect("refresh");

    println!("normal={}", normal_desktop.display());
    println!("spaced={}", spaced_desktop.display());
}
