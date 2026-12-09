#![cfg(target_os = "linux")]

mod common;

use std::fs;
use std::os::unix::fs::PermissionsExt;

use common::{BLUE_PNG, Harness, RED_PNG};
use scd_wallpaper::WallpaperConfig;

#[tokio::test]
#[ignore = "real OS session, CI step Real OS session"]
async fn linux_desktop_wallpaper_reads_kde_gnome_gsettings_and_fehbg() {
    let dir = tempfile::tempdir().unwrap();
    let kde_wall = dir.path().join("kde.png");
    let gnome_wall = dir.path().join("gnome.png");
    let feh_wall = dir.path().join("feh.png");
    fs::write(&kde_wall, RED_PNG).unwrap();
    fs::write(&gnome_wall, BLUE_PNG).unwrap();
    fs::write(&feh_wall, RED_PNG).unwrap();

    let xdg_config = dir.path().join("xdg-config");
    fs::create_dir_all(&xdg_config).unwrap();
    fs::write(
        xdg_config.join("kactivitymanagerdrc"),
        "[main]\ncurrentActivity=act-1\n",
    )
    .unwrap();
    fs::write(
        xdg_config.join("plasma-org.kde.plasma.desktop-appletsrc"),
        format!(
            "[Containments][1]\nactivityId=act-1\n\n\
             [Containments][1][Wallpaper][org.kde.image][General]\n\
             Image=file://{}\n",
            kde_wall.display()
        ),
    )
    .unwrap();

    unsafe {
        std::env::set_var("XDG_CURRENT_DESKTOP", "KDE");
        std::env::set_var("XDG_CONFIG_HOME", &xdg_config);
        std::env::remove_var("APPDIR");
    }
    let kde_harness = Harness::new(WallpaperConfig::system());
    let kde_state = kde_harness.wallpaper.follow_desktop(true).await.unwrap();
    assert!(kde_state.desktop_available);
    let kde_cached = kde_harness
        .dir
        .path()
        .join("cache")
        .join("wallpapers")
        .join(kde_state.name.unwrap());
    assert_eq!(fs::read(&kde_cached).unwrap(), RED_PNG);
    drop(kde_harness);

    let bin_dir = dir.path().join("bin");
    fs::create_dir_all(&bin_dir).unwrap();
    let gsettings_bin = bin_dir.join("gsettings");
    fs::write(
        &gsettings_bin,
        format!(
            "#!/bin/sh\n\
             if [ \"$3\" = \"color-scheme\" ]; then\n\
               echo \"'prefer-dark'\"\n\
             else\n\
               echo \"'file://{}'\"\n\
             fi\n",
            gnome_wall.display()
        ),
    )
    .unwrap();
    fs::set_permissions(&gsettings_bin, fs::Permissions::from_mode(0o755)).unwrap();
    let old_path = std::env::var("PATH").unwrap_or_default();
    unsafe {
        std::env::set_var("XDG_CURRENT_DESKTOP", "ubuntu:GNOME");
        std::env::set_var("PATH", format!("{}:{old_path}", bin_dir.display()));
    }
    let gnome_harness = Harness::new(WallpaperConfig::system());
    let gnome_state = gnome_harness.wallpaper.follow_desktop(true).await.unwrap();
    assert!(gnome_state.desktop_available);
    let gnome_cached = gnome_harness
        .dir
        .path()
        .join("cache")
        .join("wallpapers")
        .join(gnome_state.name.unwrap());
    assert_eq!(fs::read(&gnome_cached).unwrap(), BLUE_PNG);
    drop(gnome_harness);

    let fake_home = dir.path().join("home");
    fs::create_dir_all(&fake_home).unwrap();
    fs::write(
        fake_home.join(".fehbg"),
        format!(
            "#!/bin/sh\nfeh --no-fehbg --bg-fill '{}' \n",
            feh_wall.display()
        ),
    )
    .unwrap();
    unsafe {
        std::env::remove_var("XDG_CURRENT_DESKTOP");
        std::env::set_var("HOME", &fake_home);
        std::env::set_var("PATH", &old_path);
    }
    let feh_harness = Harness::new(WallpaperConfig::system());
    let feh_state = feh_harness.wallpaper.follow_desktop(true).await.unwrap();
    assert!(feh_state.desktop_available);
    let feh_cached = feh_harness
        .dir
        .path()
        .join("cache")
        .join("wallpapers")
        .join(feh_state.name.unwrap());
    assert_eq!(fs::read(&feh_cached).unwrap(), RED_PNG);
}
