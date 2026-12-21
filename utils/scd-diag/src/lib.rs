mod os_version;
mod rpc;

use sc_app::Builder;
use sc_diag_app::AppMeta;
use scd_updater::InstallKind;

pub use os_version::os_version;
pub use rpc::NO_REPORT_CODE;

pub fn install_label(kind: InstallKind) -> &'static str {
    match kind {
        InstallKind::Nsis => "nsis",
        InstallKind::Msi => "msi",
        InstallKind::Portable => "portable",
        InstallKind::MacApp => "mac_app",
        InstallKind::AppImage => "app_image",
        InstallKind::Deb => "deb",
        InstallKind::Rpm => "rpm",
        InstallKind::Aur => "aur",
        InstallKind::Flatpak => "flatpak",
        InstallKind::Source => "source",
    }
}

pub fn app_meta(version: impl Into<String>, install: impl Into<String>) -> AppMeta {
    AppMeta {
        version: version.into(),
        os: std::env::consts::OS.to_owned(),
        os_version: os_version(),
        arch: std::env::consts::ARCH.to_owned(),
        install: install.into(),
    }
}

pub fn register(app: &mut Builder) {
    rpc::register_methods(app);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn install_labels_match_serde_snake_case() {
        let all = [
            InstallKind::Nsis,
            InstallKind::Msi,
            InstallKind::Portable,
            InstallKind::MacApp,
            InstallKind::AppImage,
            InstallKind::Deb,
            InstallKind::Rpm,
            InstallKind::Aur,
            InstallKind::Flatpak,
            InstallKind::Source,
        ];
        for kind in all {
            let expected = serde_json::to_value(kind).unwrap();
            assert_eq!(expected.as_str(), Some(install_label(kind)));
        }
    }

    #[test]
    fn app_meta_populates_platform_fields() {
        let meta = app_meta("9.1.0", install_label(InstallKind::MacApp));
        assert_eq!(meta.version, "9.1.0");
        assert_eq!(meta.os, std::env::consts::OS);
        assert_eq!(meta.arch, std::env::consts::ARCH);
        assert_eq!(meta.install, "mac_app");
        assert_eq!(meta.os_version, os_version());
    }
}
